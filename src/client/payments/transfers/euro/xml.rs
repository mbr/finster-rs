//! Encodes a single regular or instant SEPA credit transfer.

use buchfink::{
    code::Currency,
    iso20022::Timestamp,
    pain001::{
        Account, Agent, Amount, ChargeBearer, Code, Execution, Header, Method, Party, PaymentType,
        Record, Remittance, Transaction, Version, Writer,
    },
};
use jiff::{civil::date, tz::Offset};
use rand::{TryRngCore, rngs::OsRng};
use rust_decimal::Decimal;

/// Identifies the layout with a date choice and `BICFI`.
pub(super) const PAIN_09: &str = Version::V09.namespace();
/// Identifies the layout with a scalar date and `BIC`.
pub(super) const PAIN_03: &str = Version::V03.namespace();

/// Holds validated transfer details for one debtor and one creditor.
pub(super) struct Payment<'a> {
    /// Selects the `INST` local instrument for instant payment only.
    pub(super) instant: bool,
    /// Names both the initiating party and the debtor.
    pub(super) debtor_name: &'a str,
    /// Identifies the account to debit.
    pub(super) debtor_iban: &'a str,
    /// Identifies the debtor's bank in the FinTS order.
    pub(super) debtor_bic: &'a str,
    /// Names the beneficiary.
    pub(super) creditor_name: &'a str,
    /// Identifies the account to credit.
    pub(super) creditor_iban: &'a str,
    /// Specifies the EUR amount in minor units.
    pub(super) cents: u64,
    /// Supplies unstructured remittance information, not an ISO purpose code.
    pub(super) purpose: Option<&'a str>,
}

impl Payment<'_> {
    /// Builds a UTF-8 document with fresh references for the negotiated layout.
    pub(super) fn encode(&self, descriptor: &str) -> Result<Vec<u8>, &'static str> {
        let version = descriptor
            .parse()
            .map_err(|()| "unsupported SEPA credit transfer descriptor")?;
        let mut nonce = [0; 16];
        OsRng
            .try_fill_bytes(&mut nonce)
            .map_err(|_| "could not generate transfer references")?;
        let id = u128::from_be_bytes(nonce);
        let created = Timestamp {
            local: Offset::UTC
                .to_datetime(jiff::Timestamp::now())
                .with()
                .subsec_nanosecond(0)
                .build()
                .map_err(|_| "invalid transfer timestamp")?,
            offset: Some(Offset::UTC),
        };
        let value = Decimal::from_i128_with_scale(i128::from(self.cents), 2);
        let debtor = Party {
            name: Some(self.debtor_name.into()),
            ..Default::default()
        };
        let header = Header {
            message_id: format!("M{id:032x}"),
            created,
            authorizations: Vec::new(),
            transaction_count: 1,
            control_sum: Some(value),
            initiating_party: debtor.clone(),
            forwarding_agent: None,
        };
        let mut tx = Transaction::new(
            format!("E{id:032x}"),
            Amount {
                value,
                currency: Currency::EUR,
            },
        );
        tx.creditor = Some(Party {
            name: Some(self.creditor_name.into()),
            ..Default::default()
        });
        tx.creditor_account = Some(Account::from_iban(self.creditor_iban));
        tx.remittance = self.purpose.map(|text| Remittance {
            unstructured: vec![text.into()],
            ..Default::default()
        });
        let group = Record {
            payment_id: format!("P{id:032x}"),
            method: Method::Transfer,
            batch_booking: None,
            transaction_count: Some(1),
            control_sum: Some(value),
            payment_type: Some(PaymentType {
                service_levels: vec![Code::Standard("SEPA".into())],
                local_instrument: self.instant.then(|| Code::Standard("INST".into())),
                ..Default::default()
            }),
            execution: Execution::Date(date(1999, 1, 1)),
            pooling_date: None,
            debtor,
            debtor_account: Account::from_iban(self.debtor_iban),
            debtor_agent: Agent {
                bic: Some(self.debtor_bic.into()),
                ..Default::default()
            },
            debtor_agent_account: None,
            debtor_agent_instruction: None,
            ultimate_debtor: None,
            charge_bearer: Some(ChargeBearer::ServiceLevel),
            charges_account: None,
            charges_agent: None,
            transactions: vec![tx],
        };
        let invalid = |_| "could not encode SEPA credit transfer";
        let mut writer = Writer::new(Vec::new(), version, &header).map_err(invalid)?;
        writer.write_record(&group).map_err(invalid)?;
        writer.finish().map_err(invalid)
    }
}

/// Checks synthetic payments without a bank connection.
#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use jiff::tz::Offset;

    use super::{PAIN_03, PAIN_09, Payment};
    use crate::client::payments::transfers::document::TransferDocument;

    /// Exercises XML quoting independently of payment text restrictions.
    const PAYMENT: Payment<'static> = Payment {
        instant: false,
        debtor_name: "A & B",
        debtor_iban: "DE09000000000000000001",
        debtor_bic: "TESTDEFFXXX",
        creditor_name: "O'Neil <Example>",
        creditor_iban: "DE79000000000000000002",
        cents: 1,
        purpose: Some("Invoice \"1\" & </Ustrd>"),
    };

    /// Checks both execution layouts, account binding and escaped payment data.
    #[test]
    fn encodes_one_immediate_transfer_in_each_layout() {
        let mut references = HashSet::new();
        for (descriptor, date) in [(PAIN_09, "<Dt>1999-01-01</Dt>"), (PAIN_03, "1999-01-01")] {
            let bytes = PAYMENT.encode(descriptor).expect("supported layout");
            let doc = TransferDocument::new(descriptor, &bytes).expect("transfer envelope");
            doc.single_account(PAYMENT.debtor_iban, Some(PAYMENT.debtor_bic))
                .expect("single transfer with matching debtor and totals");
            let xml = std::str::from_utf8(&bytes).expect("UTF-8");
            assert!(xml.contains(&format!("<ReqdExctnDt>{date}</ReqdExctnDt>")));
            assert_eq!(xml.matches("<CtrlSum>0.01</CtrlSum>").count(), 2);
            assert!(xml.contains(r#"<InstdAmt Ccy="EUR">0.01</InstdAmt>"#));
            let (header, group) = doc.parse().expect("generated transfer");
            assert_eq!(header.created.offset, Some(Offset::UTC));
            assert_eq!(header.initiating_party, group.debtor);
            assert_eq!(group.debtor.name.as_deref(), Some(PAYMENT.debtor_name));
            let tx = &group.transactions[0];
            assert_eq!(
                tx.creditor.as_ref().and_then(|c| c.name.as_deref()),
                Some(PAYMENT.creditor_name)
            );
            assert_eq!(
                tx.creditor_account.as_ref().and_then(|a| a.iban()),
                Some(PAYMENT.creditor_iban)
            );
            assert_eq!(
                tx.remittance.as_ref().expect("remittance").unstructured,
                [PAYMENT.purpose.expect("test purpose")]
            );
            for id in [&header.message_id, &group.payment_id, &tx.end_to_end_id] {
                assert!(
                    (1..=35).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric())
                );
                assert!(references.insert(id.to_owned()));
            }
        }
    }

    /// Preserves the maximum amount and omits absent remittance information.
    #[test]
    fn omits_optional_remittance() {
        let payment = Payment {
            cents: 99_999_999_999,
            purpose: None,
            ..PAYMENT
        };
        let xml =
            String::from_utf8(payment.encode(PAIN_09).expect("supported layout")).expect("UTF-8");
        assert!(xml.contains(r#"<InstdAmt Ccy="EUR">999999999.99</InstdAmt>"#));
        assert!(!xml.contains("RmtInf"));
    }

    /// Rejects unrecognized namespaces even with a familiar suffix.
    #[test]
    fn rejects_unknown_descriptor() {
        assert!(PAYMENT.encode("other:pain.001.001.09").is_err());
    }
}
