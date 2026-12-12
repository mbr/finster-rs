//! Pairs payments with required payee checks. Never requests opt-out.

mod matching;
pub(super) mod paired;

use crate::{
    client::{Client, Error, capabilities::Capabilities},
    segments::{
        hi::{Hivoos1, Hivpps1},
        hk::Hkvpp1,
    },
    transport::Transport,
};

/// Status report version supported for an individual transfer.
const REPORT: &str = "urn:iso:std:iso:20022:tech:xsd:pain.002.001.10";

/// Negotiates an opt-in check without treating opt-out as permission.
pub(super) fn request(caps: &Capabilities) -> Result<Option<Hkvpp1>, Error> {
    if !required(caps, "HKCCS")? {
        return Ok(None);
    }
    let version = caps.negotiate_bank("HIVPPS", &[1])?;
    let policy = caps
        .parameter("HIVPPS", version)
        .ok_or(Error::Unsupported("missing payee verification parameters"))?
        .decode_as::<Hivpps1>()?;
    if !policy.payment_orders.iter().any(|id| id == "HKCCS")
        || !policy.report_formats.split(';').any(|s| s == REPORT)
        || caps.tan_required("HKVPP")? != Some(false)
        || caps.tan_required("HKCCS")? != Some(true)
    {
        return Err(Error::Unsupported("unsupported payee verification policy"));
    }
    Ok(Some(Hkvpp1 {
        report_descriptors: vec![REPORT.into()],
        polling_id: None,
        max_entries: None,
        continuation: None,
    }))
}

/// Refuses a standalone order if the BPD calls for a paired VOP request.
/// No payment or verification request is transmitted by this check.
pub(crate) fn guard<T: Transport>(client: &Client<T>, payment_id: &str) -> Result<(), Error> {
    guard_parameters(client.capabilities(), payment_id)
}

/// Checks all bank-advertised VOP lists, without using account-level UPD or
/// interpreting availability of opt-out as permission to skip verification.
fn guard_parameters(caps: &Capabilities, payment_id: &str) -> Result<(), Error> {
    if required(caps, payment_id)? {
        return Err(Error::Unsupported("payment requires verification of payee"));
    }
    Ok(())
}

/// Requires a readable, consistent set of bank policies before submission.
fn required(caps: &Capabilities, payment_id: &str) -> Result<bool, Error> {
    if !caps.has_bpd() {
        return Err(Error::Protocol("missing current bank parameter data"));
    }
    let parameters = ["HIVPPS", "HIVOOS", "HIVPAS"]
        .into_iter()
        .flat_map(|name| caps.parameters(name));
    let mut required = false;
    let mut has_check = false;
    let mut has_extension = false;
    for segment in parameters {
        let orders = match segment.seg_type() {
            "HIVPPS" => {
                has_check = true;
                segment
                    .decode_as::<Hivpps1>()
                    .map_err(Error::Decode)?
                    .payment_orders
            }
            "HIVOOS" => {
                has_extension = true;
                segment
                    .decode_as::<Hivoos1>()
                    .map_err(Error::Decode)?
                    .payment_orders
            }
            "HIVPAS" => {
                has_extension = true;
                continue;
            }
            _ => continue,
        };
        required |= orders.iter().any(|id| id == payment_id);
    }
    if has_extension && !has_check {
        return Err(Error::Protocol("missing verification of payee order list"));
    }
    Ok(required)
}

#[cfg(test)]
mod tests {
    use super::guard_parameters;
    use crate::{
        client::{Error, capabilities::Capabilities},
        parse_message,
    };

    /// Builds a fresh BPD snapshot containing the supplied job declarations.
    fn snapshot(jobs: &[u8]) -> Capabilities {
        let header = b"HIBPA:3:3:4+3+280:10020030+Bank+1+1:2+210:300++60+180'";
        let wire = [header.as_slice(), jobs].concat();
        let segments = parse_message(&wire).expect("syntactically valid BPD");
        Capabilities::from_init(&segments).expect("valid BPD header")
    }

    /// A bank's opt-out list never exempts a batch from the VOP workflow.
    #[test]
    fn blocks_listed_orders_including_opt_out() {
        let bpd = snapshot(
            b"HIVPPS:4:1:4+1+1+0+0:N:S:J:J:pain.002:HKCCS:HKCSE'HIVOOS:5:1:4+1+1+0+N:HKCCM'",
        );
        for job in ["HKCCS", "HKCSE", "HKCCM"] {
            assert!(matches!(
                guard_parameters(&bpd, job),
                Err(Error::Unsupported(_))
            ));
        }
        assert!(guard_parameters(&bpd, "HKCML").is_ok());
    }

    /// Unreadable and incomplete lists cannot silently permit payments.
    #[test]
    fn refuses_indeterminate_policy() {
        assert!(guard_parameters(&Capabilities::default(), "HKCCS").is_err());
        assert!(guard_parameters(&snapshot(b""), "HKCCS").is_ok());
        for wire in [
            b"HIVPPS:4:1:4+1+1+0+0:N:S:J:J:pain.002:HKCSE'HIVPPS:5:2:4+1+1+0+new'".as_slice(),
            b"HIVPPS:4:1:4+1+1+0+0:N:S:J:J:pain.002:'",
            b"HIVOOS:4:1:4+1+1+0+N:HKCCM'",
            b"HIVPAS:4:1:4+1+1+0'",
        ] {
            assert!(guard_parameters(&snapshot(wire), "HKCCS").is_err());
        }
    }
}
