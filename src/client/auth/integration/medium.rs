//! Discovers named TAN media in an isolated initialization (PIN/TAN B.4.3.1.3).

mod order;

use sec::Secret;

use super::Authorization;
use crate::{
    client::{
        Client, Error,
        auth::{AuthError, AuthFlow, AuthOutcome, check_unchallenged, needs_medium},
        capabilities::Capabilities,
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
    /// After [`AuthError::MediumSelectionRequired`], configure a new client
    /// with the user's choice. The name is checked against the new inventory;
    /// it does not authorize a TAN submission or a decoupled status query.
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
fn inventory_init_segment(s: &ParsedSegment) -> bool {
    match s.seg_type() {
        "HIRMG" | "HIRMS" | "HITAN" | "HITAB" | "HNSHK" | "HNSHA" => true,
        "HIBPA" | "HIKOM" | "DIPINS" | "DIPAES" => s.reference() == Some(4),
        name => {
            s.reference() == Some(4)
                && name.len() == 6
                && name.starts_with("HI")
                && name.ends_with('S')
        }
    }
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

/// Selects by exact name, never by inventory ordering.
fn choose(
    version: u16,
    entries: Vec<Medium>,
    method: &Method,
    preferred: Option<&Secret<String>>,
) -> Result<Secret<String>, AuthError> {
    let mut uncertain = false;
    let mut candidates: Vec<_> = entries
        .into_iter()
        .filter_map(|entry| {
            let named = eligible(&entry, method);
            // HITAB4 admits class A but lacks the bilateral function slot.
            let unspecified = version == 4 && entry.status == 1 && entry.class == 'A';
            let name = entry.name.filter(|s| !s.reveal().trim().is_empty())?;
            if !named && !unspecified {
                return None;
            }
            uncertain |= unspecified;
            let cardless_generator = entry.class == 'G' && entry.card_number.is_none();
            Some((name, cardless_generator))
        })
        .collect();
    let mut matching = candidates
        .iter()
        .enumerate()
        .filter(|(_, (name, _))| preferred.is_none_or(|p| p == name));
    if let Some((i, _)) = matching.next()
        && matching.next().is_none()
        && (!uncertain || preferred.is_some())
    {
        let (name, cardless_generator) = candidates.swap_remove(i);
        if cardless_generator {
            tracing::warn!(
                "Selected a cardless HITAB:4 class G entry for Decoupled authentication by compatibility rule; the inventory does not declare this method binding"
            );
        }
        return Ok(name);
    }
    Err(AuthError::MediumSelectionRequired {
        candidates: candidates.into_iter().map(|(name, _)| name).collect(),
    })
}

impl<T: Transport> Client<T> {
    /// Obtains the inventory without initiating approval, returning the
    /// closed dialog ID so the next initialization cannot reuse it.
    pub(crate) async fn discover_medium(
        &mut self,
        req: &InitRequest,
    ) -> Result<Option<String>, Error> {
        let Some((version, method)) = self
            .auth
            .two_step
            .as_ref()
            .and_then(|s| s.selected.as_ref())
        else {
            return Ok(None);
        };
        if !needs_medium(method) || self.auth.medium.is_some() {
            return Ok(None);
        }
        if method.initialization != 0 {
            return Err(AuthError::Unsupported(
                "requires a different PIN initialization procedure",
            )
            .into());
        }
        // B.4.3.1.3: the bank ignores the designation only for this probe.
        let flow = AuthFlow::new(*version, method, Some(Secret::new("noreference".into())))?;
        let mut builder = self.dialog.identification_builder(req, 0)?;
        let n = flow.start(&mut builder, "HKTAB")?;
        let function = self.auth.function();
        let reply = self
            .send(builder, &function, Submission::Control(None), &[3, 4, n])
            .await?;
        if reply.feedback().any(|(_, c)| {
            !matches!(
                c.message.code(),
                "0010" | "0020" | "0940" | "1040" | "3050" | "3060" | "3076" | "3920"
            )
        }) || reply.raw().iter().any(|s| !inventory_init_segment(s))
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
        let caps = Capabilities::from_init(reply.raw())?;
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
        let selected = choose(
            version,
            entries,
            method,
            self.auth.preferred_medium.as_ref(),
        );
        let closed = self.dialog.id().to_owned();
        self.finish_dialog_with(&function).await?;
        self.dialog.restart();
        self.auth.medium = Some(selected?);
        Ok(Some(closed))
    }
}
