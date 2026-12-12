//! Encodes a single regular or instant SEPA credit transfer.

use jiff::Timestamp;
use rand::{TryRngCore, rngs::OsRng};

/// Identifies the layout with a date choice and `BICFI`.
pub(super) const PAIN_09: &str = "urn:iso:std:iso:20022:tech:xsd:pain.001.001.09";
/// Identifies the layout with a scalar date and `BIC`.
pub(super) const PAIN_03: &str = "urn:iso:std:iso:20022:tech:xsd:pain.001.001.03";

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
        let (execution, bic_tag) = match descriptor {
            PAIN_09 => ("<Dt>1999-01-01</Dt>", "BICFI"),
            PAIN_03 => ("1999-01-01", "BIC"),
            _ => return Err("unsupported SEPA credit transfer descriptor"),
        };
        let instrument = if self.instant {
            "<LclInstrm><Cd>INST</Cd></LclInstrm>"
        } else {
            ""
        };
        let mut nonce = [0; 16];
        OsRng
            .try_fill_bytes(&mut nonce)
            .map_err(|_| "could not generate transfer references")?;
        let id = u128::from_be_bytes(nonce);
        let created = Timestamp::now();
        let amount = format!("{}.{:02}", self.cents / 100, self.cents % 100);
        let remittance = match self.purpose {
            Some(text) => format!("<RmtInf><Ustrd>{}</Ustrd></RmtInf>", escape(text)),
            None => String::new(),
        };
        let xml = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<Document xmlns="{descriptor}">
  <CstmrCdtTrfInitn>
    <GrpHdr>
      <MsgId>M{id:032x}</MsgId>
      <CreDtTm>{created:.0}</CreDtTm>
      <NbOfTxs>1</NbOfTxs>
      <CtrlSum>{amount}</CtrlSum>
      <InitgPty><Nm>{debtor}</Nm></InitgPty>
    </GrpHdr>
    <PmtInf>
      <PmtInfId>P{id:032x}</PmtInfId>
      <PmtMtd>TRF</PmtMtd>
      <NbOfTxs>1</NbOfTxs>
      <CtrlSum>{amount}</CtrlSum>
      <PmtTpInf><SvcLvl><Cd>SEPA</Cd></SvcLvl>{instrument}</PmtTpInf>
      <ReqdExctnDt>{execution}</ReqdExctnDt>
      <Dbtr><Nm>{debtor}</Nm></Dbtr>
      <DbtrAcct><Id><IBAN>{debtor_iban}</IBAN></Id></DbtrAcct>
      <DbtrAgt><FinInstnId><{bic_tag}>{bic}</{bic_tag}></FinInstnId></DbtrAgt>
      <ChrgBr>SLEV</ChrgBr>
      <CdtTrfTxInf>
        <PmtId><EndToEndId>E{id:032x}</EndToEndId></PmtId>
        <Amt><InstdAmt Ccy="EUR">{amount}</InstdAmt></Amt>
        <Cdtr><Nm>{creditor}</Nm></Cdtr>
        <CdtrAcct><Id><IBAN>{creditor_iban}</IBAN></Id></CdtrAcct>
        {remittance}
      </CdtTrfTxInf>
    </PmtInf>
  </CstmrCdtTrfInitn>
</Document>"#,
            debtor = escape(self.debtor_name),
            debtor_iban = escape(self.debtor_iban),
            bic = escape(self.debtor_bic),
            creditor = escape(self.creditor_name),
            creditor_iban = escape(self.creditor_iban),
        );
        Ok(xml.into_bytes())
    }
}

/// Escapes XML metacharacters in validated payment text.
fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&apos;"),
            _ => escaped.push(c),
        }
    }
    escaped
}

/// Checks synthetic payments without a bank connection.
#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use jiff::Timestamp;
    use roxmltree::Document;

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
            TransferDocument::new(descriptor, &bytes)
                .expect("transfer envelope")
                .single_account(PAYMENT.debtor_iban, Some(PAYMENT.debtor_bic))
                .expect("single transfer with matching debtor and totals");
            let xml = std::str::from_utf8(&bytes).expect("UTF-8");
            assert!(xml.contains(&format!("<ReqdExctnDt>{date}</ReqdExctnDt>")));
            let doc = Document::parse(xml).expect("valid XML");
            let values = |name| {
                doc.descendants()
                    .filter(|n| n.has_tag_name((descriptor, name)))
                    .filter_map(|n| n.text())
                    .collect::<Vec<_>>()
            };
            assert_eq!(
                values("Nm"),
                [
                    PAYMENT.debtor_name,
                    PAYMENT.debtor_name,
                    PAYMENT.creditor_name
                ]
            );
            assert_eq!(values("IBAN"), [PAYMENT.debtor_iban, PAYMENT.creditor_iban]);
            assert_eq!(values("Ustrd"), [PAYMENT.purpose.expect("test purpose")]);
            assert_eq!(values("InstdAmt"), ["0.01"]);
            assert_eq!(values("CtrlSum"), ["0.01", "0.01"]);
            assert!(values("CreDtTm")[0].parse::<Timestamp>().is_ok());
            for name in ["MsgId", "PmtInfId", "EndToEndId"] {
                let id = values(name)[0];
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
