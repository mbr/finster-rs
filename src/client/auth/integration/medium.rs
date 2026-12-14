//! Discovers named TAN media in an isolated initialization (PIN/TAN B.4.3.1.3).

mod order;

use std::collections::HashSet;

use sec::Secret;

use super::Authorization;
use crate::{
    client::{
        Client, Error,
        auth::{AuthError, AuthFlow, AuthOutcome, check_unchallenged, needs_medium},
        capabilities::{Capabilities, is_bpd_parameter},
        session::Submission,
    },
    dialog::init::InitRequest,
    field::security::{media::medium::Medium, params::Method},
    segments::hi::{Hitab1, Hitab2, Hitab3, Hitab4, Hitab5},
    transport::Transport,
    wire::ParsedSegment,
};

impl Authorization {
    /// Requests a particular TAN medium by its exact inventory name.
    ///
    /// The name must identify exactly one eligible entry. [`Self::headless`]
    /// skips two-step methods that forbid a designation; otherwise such methods
    /// ignore this setting. Selection never authorizes a TAN or a status query.
    pub fn with_medium(mut self, name: Secret<String>) -> Self {
        self.preferred_medium = Some(name);
        self
    }
}

/// Extracts exactly one inventory bound to the transmitted segment.
fn inventory(
    segments: &[ParsedSegment],
    reference: u16,
    expected: Option<u16>,
) -> Result<(u16, Vec<Medium>), AuthError> {
    let mut replies = segments.iter().filter(|s| s.seg_type() == "HITAB");
    let s = replies
        .next()
        .ok_or(AuthError::Unexpected("missing TAN medium inventory"))?;
    if replies.next().is_some()
        || s.reference() != Some(reference)
        || expected.is_some_and(|v| s.version() != v)
    {
        return Err(AuthError::Unexpected("ambiguous TAN medium inventory"));
    }
    match s.version() {
        1 => s.decode_as::<Hitab1>().map(|p| p.entries),
        2 => s.decode_as::<Hitab2>().map(|p| p.entries),
        3 => s.decode_as::<Hitab3>().map(|p| p.entries),
        4 => s.decode_as::<Hitab4>().map(|p| p.entries),
        5 => s.decode_as::<Hitab5>().map(|p| p.entries),
        _ => {
            return Err(AuthError::Unsupported(
                "unknown TAN medium inventory version",
            ));
        }
    }
    .map(|entries| (s.version(), entries))
    .map_err(AuthError::Decode)
}

/// Recognizes inventory data and inert HKVVB parameter declarations.
fn inventory_init_segments(segments: &[ParsedSegment], settings_reference: u16) -> bool {
    let mut skipped = HashSet::new();
    segments.iter().all(|s| {
        let name = s.seg_type();
        match name {
            "HIRMG" | "HIRMS" | "HITAN" | "HITAB" | "HNSHK" | "HNSHA" => true,
            "HIKIM" => s.reference().is_none(),
            _ if is_bpd_parameter(s, settings_reference) => {
                if !name.starts_with('H') && skipped.insert(name) {
                    tracing::debug!(
                        segment = name,
                        version = s.version(),
                        "Ignoring extension parameters during TAN device discovery"
                    );
                }
                true
            }
            _ => false,
        }
    })
}

/// Requires an active, named medium attributable to the selected method.
fn eligible(entry: &Medium, method: &Method) -> bool {
    entry.status == 1
        && match entry.class {
            'B' => entry.security_function == Some(method.function),
            'M' => method.scheme.as_deref() == Some("mobileTAN"),
            // Only the read-side HITAB4 app layout lacks a generator card.
            'G' if entry.card_number.is_none() => method.scheme.as_deref() == Some("Decoupled"),
            'G' => matches!(method.scheme.as_deref(), Some("HHD" | "HHDUC" | "HHDOPT1")),
            _ => false,
        }
}

/// Names eligible for selection, without exposing other inventory fields.
#[derive(Default)]
struct Candidates {
    /// Bank designations, preserving duplicates for ambiguity checks.
    names: Vec<Secret<String>>,
    /// The inventory does not identify a method for every candidate.
    uncertain: bool,
}

impl Candidates {
    /// Keeps only active, named devices usable without activation or rollover.
    fn from_inventory(version: u16, entries: Vec<Medium>, method: &Method) -> Self {
        let mut candidates = Self::default();
        for entry in entries {
            // HITAB4 admits class A but lacks the bilateral function slot.
            let unspecified = version == 4 && entry.status == 1 && entry.class == 'A';
            if !unspecified && !eligible(&entry, method) {
                continue;
            }
            if let Some(name) = entry.name.filter(|s| !s.reveal().trim().is_empty()) {
                candidates.names.push(name);
                let cardless = entry.class == 'G' && entry.card_number.is_none();
                candidates.uncertain |= unspecified || cardless;
            }
        }
        candidates
    }

    /// Reports an invalid designation without logging inventory data.
    fn unresolved(&self) -> AuthError {
        AuthError::MediumSelectionRequired {
            candidates: self.names.clone(),
        }
    }
}

/// Outcome after checking whether identification requires device discovery.
pub(crate) enum MediumDiscovery {
    /// Initialization can proceed, excluding any closed inventory dialog ID.
    Ready(Option<String>),
    /// The caller must choose from this closed dialog's inventory.
    Choose(Inventory),
}

/// Binds a choice to the snapshot from a single closed inventory dialog.
pub(crate) struct Inventory {
    /// Dialog ID that cannot be reused for initialization.
    closed: String,
    /// Eligible names and their method attribution.
    candidates: Candidates,
}

impl Inventory {
    /// Returns only eligible designations, preserving wire order and duplicates.
    pub(crate) fn names(&self) -> &[Secret<String>] {
        &self.candidates.names
    }

    /// Binds an unambiguous wire name without authorizing any challenge.
    pub(crate) fn select(
        mut self,
        i: usize,
        auth: &mut Authorization,
    ) -> Result<String, AuthError> {
        let chosen = self
            .names()
            .get(i)
            .ok_or_else(|| self.candidates.unresolved())?;
        if self
            .names()
            .iter()
            .enumerate()
            .any(|(j, n)| j != i && n == chosen)
        {
            return Err(self.candidates.unresolved());
        }
        auth.medium = Some(self.candidates.names.swap_remove(i));
        Ok(self.closed)
    }

    /// Only headless callers opt into resolving a legacy device by elimination.
    fn resolve(self, auth: &mut Authorization) -> Result<MediumDiscovery, AuthError> {
        let i = if let Some(name) = &auth.preferred_medium {
            self.names()
                .iter()
                .position(|n| n == name)
                .ok_or_else(|| self.candidates.unresolved())?
        } else if self.names().len() == 1
            && (!self.candidates.uncertain
                || auth.two_step.as_ref().is_some_and(|s| s.sole_automatic))
        {
            0
        } else if self.names().is_empty() || auth.headless {
            return Err(self.candidates.unresolved());
        } else {
            return Ok(MediumDiscovery::Choose(self));
        };
        self.select(i, auth)
            .map(|id| MediumDiscovery::Ready(Some(id)))
    }
}

impl<T: Transport> Client<T> {
    /// Obtains the inventory without initiating approval, returning the
    /// closed dialog ID so the next initialization cannot reuse it.
    pub(crate) async fn discover_medium(
        &mut self,
        req: &InitRequest,
    ) -> Result<MediumDiscovery, Error> {
        let Some((version, method)) = self
            .auth
            .two_step
            .as_ref()
            .and_then(|s| s.selected.as_ref())
        else {
            return Ok(MediumDiscovery::Ready(None));
        };
        let preferred = method.medium_name != 0 && self.auth.preferred_medium.is_some();
        if self.auth.medium.is_some() || !(needs_medium(method) || preferred) {
            return Ok(MediumDiscovery::Ready(None));
        }
        if method.initialization != 0 {
            return Err(AuthError::Unsupported(
                "requires a different PIN initialization procedure",
            )
            .into());
        }
        // B.4.3.1.3: the bank ignores the designation only for this probe.
        let flow = AuthFlow::new(*version, method, Some(Secret::new("noreference".into())))?;
        let (mut builder, settings_reference) = self.dialog.identification_builder(req, 0)?;
        let n = flow.start(&mut builder, "HKTAB")?;
        let function = self.auth.function();
        let reply = self
            .send(
                builder,
                &function,
                Submission::Control(None),
                &[3, settings_reference, n],
            )
            .await?;
        if reply.feedback().any(|(reference, c)| {
            if c.message.code() == "3050" {
                return reference != Some(settings_reference);
            }
            !matches!(
                c.message.code(),
                "0010" | "0020" | "0940" | "1040" | "3060" | "3076" | "3920"
            )
        }) || !inventory_init_segments(reply.raw(), settings_reference)
        {
            return Err(AuthError::Unexpected("unexpected TAN inventory response").into());
        }
        let exempt = reply.raw().iter().any(|s| s.seg_type() == "HITAN");
        if exempt {
            if !matches!(flow.receive(reply.raw(), 3, n)?, AuthOutcome::Complete) {
                return Err(AuthError::Unexpected("TAN inventory requires approval").into());
            }
        } else {
            check_unchallenged(reply.raw())?;
        }
        let caps = Capabilities::from_init_for(reply.raw(), settings_reference)?;
        caps.validate_login(self.dialog.bank_code(), self.dialog.user_id())?;
        self.auth.ingest(&caps)?;
        let (version, entries) = if reply.raw().iter().any(|s| s.seg_type() == "HITAB") {
            inventory(reply.raw(), n, None)?
        } else if exempt {
            self.fetch_inventory(&function, &caps).await?
        } else {
            return Err(AuthError::Unexpected("missing inventory or SCA exemption").into());
        };
        let (_, method) = self
            .auth
            .two_step
            .as_ref()
            .and_then(|s| s.selected.as_ref())
            .ok_or(AuthError::NoMethod)?;
        let candidates = Candidates::from_inventory(version, entries, method);
        let closed = self.dialog.id().to_owned();
        self.finish_dialog_with(&function).await?;
        self.dialog.restart();
        Ok(Inventory { candidates, closed }.resolve(&mut self.auth)?)
    }
}

#[cfg(test)]
mod tests {
    use super::{Candidates, inventory, inventory_init_segments};
    use crate::{parse_message, segments::hi::Hitans6};

    /// Maps standard generator and mobile classes independently of wire order.
    #[test]
    fn standard_media_match_the_advertised_scheme() {
        let wire = b"HITAB:5:2:3+0+M:1:::::::::::Phone+G:1:CARD:01:::::::::Reader'";
        let list = parse_message(wire).expect("version two inventory");
        for (scheme, expected) in [("mobileTAN:", "Phone"), ("HHD:1.4", "Reader")] {
            let params = format!(
                "HITANS:3:6:2+1+1+1+N:N:0:921:2:ID:{scheme}:Name:6:1:Label:80:N:4:N:0:0:N:N:00:2:N:9'"
            );
            let method = parse_message(params.as_bytes()).expect("parameters")[0]
                .decode_as::<Hitans6>()
                .expect("method")
                .methods
                .remove(0);
            let (version, entries) = inventory(&list, 3, Some(2)).expect("inventory");
            let choices = Candidates::from_inventory(version, entries, &method);
            assert_eq!(choices.names.len(), 1);
            assert_eq!(choices.names[0].reveal(), expected);
            assert!(!choices.uncertain);
        }
    }

    /// An unbound name is not enough to distinguish between two app methods.
    #[test]
    fn legacy_inventory_requires_one_automatic_method() {
        let mut auth = super::Authorization::headless();
        let app = "2:APP:Decoupled::Approve:::Status:80:N:4:N:0:2:N:N:00:2:N:9:2:15:3::J";
        let params = format!(
            "HIRMS:2:2:4+3920::Allowed:921:922'HITANS:3:7:4+1+1+1+N:N:0:921:{app}:922:{app}'"
        );
        let caps =
            super::Capabilities::from_init(&parse_message(params.as_bytes()).expect("parameters"))
                .expect("capabilities");
        auth.after_sync(&caps).expect("app method");
        let list = parse_message(b"HITAB:5:4:3+0+G:1:::::::::::Phone'").expect("inventory");
        let (version, entries) = inventory(&list, 3, Some(4)).expect("cardless app");
        let (_, method) = auth
            .two_step
            .as_ref()
            .and_then(|s| s.selected.as_ref())
            .expect("method binding");
        let candidates = Candidates::from_inventory(version, entries, method);
        let devices = super::Inventory {
            closed: "media".into(),
            candidates,
        };
        assert!(
            matches!(devices.resolve(&mut auth), Err(super::AuthError::MediumSelectionRequired { candidates }) if candidates.len() == 1)
        );
        assert!(auth.medium.is_none());
    }

    /// Neither the probe nor an explicit order accepts an unrelated inventory.
    #[test]
    fn inventory_binds_version_and_reference() {
        let wire = b"HITAB:5:4:3+0'";
        let one = parse_message(wire).expect("inventory");
        assert!(inventory(&one, 5, None).is_err());
        assert!(inventory(&one, 3, Some(5)).is_err());
        let duplicate = parse_message(&[wire.as_slice(), wire].concat()).expect("inventories");
        assert!(inventory(&duplicate, 3, None).is_err());
    }

    /// An extension is inert only as a parameter of the settings request.
    #[test]
    fn extensions_are_scoped_to_settings() {
        let settings = parse_message(b"XITSTS:9:1:6+opaque'").expect("parameter");
        assert!(inventory_init_segments(&settings, 6));
        assert!(!inventory_init_segments(&settings, 4));
        let unrelated = parse_message(b"XITST:9:1:6+opaque'").expect("non-parameter");
        assert!(!inventory_init_segments(&unrelated, 6));
        for wire in [b"HISYN:9:4:6+system'".as_slice(), b"HIUPD:9:6:6+account'"] {
            let personal = parse_message(wire).expect("unsolicited personal data");
            assert!(!inventory_init_segments(&personal, 6));
        }
    }
}
