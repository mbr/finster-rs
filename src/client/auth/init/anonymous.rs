//! Fetches bank parameters in a distinct unsigned dialog (Formals C.5).

use crate::{
    client::{
        Client, Error, FeedbackHandler,
        capabilities::{Capabilities, is_bpd_parameter},
    },
    dialog::{DialogError, init::InitRequest},
    field::{
        CountryCode,
        administration::feedback::{Feedback, Scope},
        security::tan::{OrderDetails, Process},
    },
    parse_message,
    segments::{
        Segment,
        hi::{Hibpa3, Hikim2, Hirmg2, Hirms2},
        hk::{Hkend1, Hkidn2, Hktan6, Hkvvb3},
        hn::{Hnhbk3, Hnhbs1},
    },
    transport::Transport,
    wire::{
        ParsedSegment,
        writer::{MessageWriter, WriteError},
    },
};

/// Adds unsigned message boundaries without using personalized dialog state.
fn frame(id: &str, number: u16, trailer: u16, mut body: Vec<u8>) -> Result<Vec<u8>, WriteError> {
    Segment::new(trailer, Hnhbs1::new(number)).write_to(&mut MessageWriter::new(&mut body))?;
    let mut bytes = Vec::new();
    Hnhbk3::new(id, number, body.len())?.write_to(&mut MessageWriter::new(&mut bytes))?;
    bytes.extend(body);
    Ok(bytes)
}

/// Builds the guest identification and SCA capability signal (PIN/TAN B.4.3).
fn initialization(bank: &str, req: &InitRequest) -> Result<Vec<u8>, WriteError> {
    let mut guest = Hkidn2::new(bank, "9999999999", "0");
    guest.system_required = false;
    let mut body = Vec::new();
    let mut writer = MessageWriter::new(&mut body);
    Segment::new(2, guest).write_to(&mut writer)?;
    Segment::new(3, Hkvvb3::new(req.product_id(), req.product_version())).write_to(&mut writer)?;
    Segment::new(
        4,
        Hktan6 {
            process: Process::Start,
            details: OrderDetails {
                order_type: Some("HKIDN".into()),
                ..Default::default()
            },
        },
    )
    .write_to(&mut writer)?;
    frame("0", 1, 5, body)
}

/// Binds the unsigned reply to its request and validates every feedback group.
fn reply(
    bytes: &[u8],
    id: Option<&str>,
    number: u16,
    warnings: &mut crate::diagnostics::FeedbackWarnings,
    handler: Option<&FeedbackHandler>,
) -> Result<(String, Vec<ParsedSegment>), Error> {
    let segments = parse_message(bytes).map_err(DialogError::Parse)?;
    let [header, global, rest @ .., trailer] = segments.as_slice() else {
        return Err(DialogError::InconsistentFrame.into());
    };
    let header = header.decode_as::<Hnhbk3>()?;
    let trailer = trailer.decode_as::<Hnhbs1>()?;
    if header.message_size != bytes.len() as u64
        || header.message_number != number
        || trailer.message_number != number
        || header.dialog_id == "0"
        || id.is_some_and(|id| id != header.dialog_id)
        || header
            .reference
            .as_ref()
            .is_none_or(|r| r.dialog_id != header.dialog_id || r.message_number != number)
        || segments
            .iter()
            .enumerate()
            .any(|(i, s)| usize::from(s.seg_num()) != i + 1)
    {
        return Err(DialogError::InconsistentFrame.into());
    }
    let mut entries: Vec<_> = global
        .decode_as::<Hirmg2>()?
        .entries
        .into_iter()
        .map(|entry| Feedback {
            scope: Scope::Message,
            entry,
        })
        .collect();
    let mut seen = [false; 5];
    let mut data = Vec::new();
    for seg in rest {
        match seg.seg_type() {
            "HIRMS" => {
                let feedback = seg.decode_as::<Hirms2>()?;
                if !(2..=if id.is_none() { 4 } else { 2 }).contains(&feedback.reference)
                    || std::mem::replace(&mut seen[usize::from(feedback.reference)], true)
                {
                    return Err(DialogError::InconsistentFrame.into());
                }
                let scope = Scope::Segment(feedback.reference);
                entries.extend(
                    feedback
                        .entries
                        .into_iter()
                        .map(|entry| Feedback { scope, entry }),
                );
            }
            _ if id.is_some() => return Err(Error::Protocol("unexpected anonymous close payload")),
            // Neither guest UPD nor its accounts may enter the caller's snapshot.
            "HIUPA" | "HIUPD" if seg.reference() == Some(3) => (),
            "HIKIM" => {
                seg.decode_as::<Hikim2>()?;
            }
            _ if is_bpd_parameter(seg, 3) => data.push(seg.clone()),
            _ => {
                return Err(Error::Protocol(
                    "unexpected anonymous initialization payload",
                ));
            }
        }
    }
    if let Some(handler) = handler {
        handler(&entries);
    }
    let mut acknowledged = false;
    for feedback in &entries {
        let code = feedback.entry.message.code();
        warnings.observe(code);
        match (id.is_some(), code) {
            (false, "0010" | "0020") | (true, "0100") => acknowledged = true,
            (true, "0010" | "0020") | (false, "1040" | "1041" | "3060" | "3076") => (),
            // HKVVB may announce replacement parameters (Formals C.3.1).
            (_, "3050") if feedback.scope == Scope::Segment(3) => (),
            _ => return Err(Error::BankRejected { feedback: entries }),
        }
    }
    if !acknowledged {
        return Err(Error::Protocol("missing anonymous dialog acknowledgment"));
    }
    Ok((header.dialog_id, data))
}

impl<T: Transport> Client<T> {
    /// Returns only BPD, after a positively acknowledged unsigned close.
    pub(super) async fn anonymous_bpd(&mut self, req: &InitRequest) -> Result<Capabilities, Error> {
        let bank = self.dialog.bank_code();
        let request = initialization(bank, req)?;
        let bytes = crate::diagnostics::exchange(&self.transport, &request)
            .await
            .map_err(|e| Error::Transport(Box::new(e)))?;
        let mut warnings = Default::default();
        let handler = self.feedback_handler.as_deref();
        let (id, data) = reply(&bytes, None, 1, &mut warnings, handler)?;
        let bpa = data
            .iter()
            .find(|s| s.seg_type() == "HIBPA")
            .ok_or(Error::Protocol("anonymous BPD missing"))?
            .decode_as::<Hibpa3>()?;
        if !bpa.versions.contains(&300) {
            return Err(Error::Protocol("bank does not advertise FinTS 3.0"));
        }
        if bpa.bank.country != CountryCode::GERMANY || bpa.bank.code.as_deref() != Some(bank) {
            return Err(Error::Protocol("anonymous BPD belongs to another bank"));
        }
        let caps = Capabilities::from_init_for(&data, 3)?;
        let mut end = Vec::new();
        Segment::new(2, Hkend1 { id: id.clone() }).write_to(&mut MessageWriter::new(&mut end))?;
        let request = frame(&id, 2, 3, end)?;
        let bytes = crate::diagnostics::exchange(&self.transport, &request)
            .await
            .map_err(|e| Error::Transport(Box::new(e)))?;
        reply(&bytes, Some(&id), 2, &mut warnings, handler)?;
        Ok(caps)
    }
}

#[cfg(test)]
mod tests {
    use std::{
        convert::Infallible,
        sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        },
    };

    use sec::Secret;

    use super::{Client, InitRequest, Transport, reply};
    use crate::{dialog::DialogConfig, parse_message};

    /// Constructs a measured plaintext bank reply independently from the encoder.
    fn response(id: &str, number: u16, body: &str, trailer: u16) -> Vec<u8> {
        let tail = format!("+300+{id}+{number}+{id}:{number}'{body}HNHBS:{trailer}:1+{number}'");
        format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes()
    }

    /// Checks the complete outgoing segment sequence for credential isolation.
    struct GuestPeer(AtomicUsize);

    impl Transport for GuestPeer {
        type Error = Infallible;
        async fn exchange(&self, bytes: &[u8]) -> Result<Vec<u8>, Infallible> {
            let segments = parse_message(bytes).expect("anonymous request");
            let names = segments.iter().map(|s| s.seg_type()).collect::<Vec<_>>();
            match self.0.fetch_add(1, Ordering::Relaxed) {
                0 => {
                    assert_eq!(names, ["HNHBK", "HKIDN", "HKVVB", "HKTAN", "HNHBS"]);
                    let wire = std::str::from_utf8(bytes).expect("ASCII fixture");
                    assert!(wire.ends_with(concat!(
                        "+300+0+1'",
                        "HKIDN:2:2+280:10020030+9999999999+0+0'",
                        "HKVVB:3:3+0+0+0+test+1'",
                        "HKTAN:4:6+4+HKIDN'HNHBS:5:1+1'"
                    )));
                    Ok(response(
                        "guest",
                        1,
                        "HIRMG:2:2+0010::OK+1040::New parameters'HIBPA:3:3:3+3+280:10020030+Bank+1+1:2:3+300+100'HIUPA:4:4:3+9999999999+4+0'XITSTS:5:1:3+opaque'",
                        6,
                    ))
                }
                1 => {
                    assert_eq!(names, ["HNHBK", "HKEND", "HNHBS"]);
                    assert!(
                        std::str::from_utf8(bytes)
                            .expect("ASCII fixture")
                            .ends_with("+guest+2'HKEND:2:1+guest'HNHBS:3:1+2'")
                    );
                    Ok(response(
                        "guest",
                        2,
                        "HIRMG:2:2+0010::OK'HIRMS:3:2:2+0100::Closed'",
                        4,
                    ))
                }
                _ => panic!("unexpected third guest exchange"),
            }
        }
    }

    #[tokio::test]
    async fn guest_dialog_exposes_bank_parameters_only() {
        let mut client = Client::new(
            GuestPeer(AtomicUsize::new(0)),
            DialogConfig {
                bank_code: "10020030".into(),
                user_id: "unused".into(),
                pin: Secret::new("unused".into()),
                system_id: Some("unused".into()),
            },
        );
        let replies = Arc::new(AtomicUsize::new(0));
        let count = replies.clone();
        client.on_feedback(move |feedback| {
            let expected = match count.fetch_add(1, Ordering::Relaxed) {
                0 => ["0010", "1040"],
                1 => ["0010", "0100"],
                _ => panic!("duplicate guest feedback"),
            };
            assert!(feedback.iter().map(|f| f.entry.message.code()).eq(expected));
        });
        let caps = client
            .anonymous_bpd(&InitRequest::with_product("test", "1"))
            .await
            .expect("guest BPD");
        assert_eq!(replies.load(Ordering::Relaxed), 2);
        assert_eq!(caps.bpd_version(), 3);
        assert!(caps.allowed_functions().is_none());
        assert_eq!(caps.upd_version(), 0);
        assert_eq!(client.dialog.id(), "0");
    }

    /// An unsigned rejection includes the surrounding notices and references.
    #[test]
    fn anonymous_rejection_retains_all_feedback() {
        let body = concat!(
            "HIRMG:2:2+9050::Rejected'",
            "HIRMS:3:2:3+3050::Parameters+9210:2:Invalid product'",
        );
        let error = reply(
            &response("guest", 1, body, 4),
            None,
            1,
            &mut Default::default(),
            None,
        )
        .expect_err("rejected discovery");
        let feedback = error.feedback();
        assert_eq!(feedback.len(), 3);
        assert_eq!(feedback[0].scope, super::Scope::Message);
        assert_eq!(feedback[1].entry.message.code(), "3050");
        assert_eq!(feedback[2].scope, super::Scope::Segment(3));
        assert_eq!(feedback[2].entry.message.text(), Some("Invalid product"));
    }

    #[test]
    fn rejects_challenges_personal_permissions_and_misbound_closes() {
        for extra in [
            "HIRMS:3:2:3+3920::Allowed:900'",
            "HIRMS:3:2:4+0030::Challenge'",
            "HISYN:3:4:4+assigned'",
            "XITSTS:3:1:4+opaque'",
        ] {
            let body = format!("HIRMG:2:2+0010::OK'{extra}");
            assert!(
                reply(
                    &response("guest", 1, &body, 4),
                    None,
                    1,
                    &mut Default::default(),
                    None,
                )
                .is_err()
            );
        }
        assert!(
            reply(
                &response("other", 2, "HIRMG:2:2+0100::Closed'", 3),
                Some("guest"),
                2,
                &mut Default::default(),
                None,
            )
            .is_err()
        );
    }
}
