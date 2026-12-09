//! Prevents sending a payment on its own when the bank requires VOP.

use crate::{
    client::{Client, Error, capabilities::Capabilities},
    segments::hi::{Hivoos1, Hivpps1},
    transport::Transport,
};

/// Refuses a standalone order if the BPD calls for a paired VOP request.
/// No payment or verification request is transmitted by this check.
pub(crate) fn guard<T: Transport>(client: &Client<T>, payment_id: &str) -> Result<(), Error> {
    guard_parameters(client.capabilities(), payment_id)
}

/// Checks all bank-advertised VOP lists, without using account-level UPD or
/// interpreting availability of opt-out as permission to skip verification.
fn guard_parameters(caps: &Capabilities, payment_id: &str) -> Result<(), Error> {
    if !caps.has_bpd() {
        return Err(Error::Protocol("missing current bank parameter data"));
    }
    let parameters = ["HIVPPS", "HIVOOS", "HIVPAS"]
        .into_iter()
        .flat_map(|name| caps.parameters(name));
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
        if orders.iter().any(|id| id == payment_id) {
            return Err(Error::Unsupported("payment requires verification of payee"));
        }
    }
    if has_extension && !has_check {
        return Err(Error::Protocol("missing verification of payee order list"));
    }
    Ok(())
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
