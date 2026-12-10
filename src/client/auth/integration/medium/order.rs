//! Fetches the inventory when an exempt HKTAB initialization did not inline it.

use super::inventory;
use crate::{
    client::{
        Client, Error,
        auth::{AuthError, check_unchallenged},
        capabilities::Capabilities,
        session::Submission,
    },
    dialog::MessageBuilder,
    field::security::media::{Selection, medium::Medium},
    segments::hk::{Hktab2, Hktab3, Hktab4, Hktab5},
    transport::Transport,
};

impl<T: Transport> Client<T> {
    /// Sends only the advertised PIN-only inventory order in the discovery dialog.
    pub(super) async fn fetch_inventory(
        &mut self,
        function: &str,
        caps: &Capabilities,
    ) -> Result<(u16, Vec<Medium>), Error> {
        if caps.tan_required("HKTAB")? != Some(false) {
            return Err(
                AuthError::Unsupported("TAN medium inventory not advertised as PIN-only").into(),
            );
        }
        // HITAB version 1 has no designation field.
        let version = caps.negotiate_bank("HITABS", &[2, 3, 4, 5])?;
        let mut builder = MessageBuilder::new();
        let selection = Selection::Active;
        let n = match version {
            2 => builder.push(Hktab2 { selection }),
            3 => builder.push(Hktab3 { selection }),
            4 => builder.push(Hktab4 {
                selection,
                class: 'A',
            }),
            5 => builder.push(Hktab5 {
                selection,
                class: 'A',
            }),
            _ => return Err(AuthError::Unsupported("unknown TAN inventory version").into()),
        }?;
        let reply = self
            .send(builder, function, Submission::Control(None), &[n])
            .await?;
        check_unchallenged(reply.raw())?;
        if reply
            .feedback()
            .any(|(_, c)| !matches!(c.message.code(), "0010" | "0020"))
            || reply.raw().iter().any(|s| {
                !matches!(
                    s.seg_type(),
                    "HIRMG" | "HIRMS" | "HITAB" | "HNSHK" | "HNSHA"
                )
            })
        {
            return Err(AuthError::Unexpected("unexpected TAN inventory order response").into());
        }
        Ok(inventory(reply.raw(), n, Some(version))?)
    }
}
