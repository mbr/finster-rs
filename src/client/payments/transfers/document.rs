//! Checks supplied ISO 20022 credit transfer documents without rewriting them.

use buchfink::{
    code::Currency,
    pain001::{Code, Execution, Header, Method, Reader, Record, Version},
};
use jiff::civil::Date;
use rust_decimal::Decimal;

use crate::client::Error;

/// Returns whether a descriptor has an implemented credit transfer layout.
pub fn supported_descriptor(value: &str) -> bool {
    value.parse::<Version>().is_ok()
}

/// An externally schema-validated UTF-8 transfer document and its FinTS URN.
/// The client checks the supported profile, not the complete ISO or DFU schema.
#[derive(Clone, Copy)]
pub struct TransferDocument<'a> {
    /// Bank format identifier.
    descriptor: &'a str,
    /// Original binary data element.
    bytes: &'a [u8],
}

/// Values checked across one payment information group.
pub(crate) struct Summary {
    /// Number of individual transfer instructions.
    pub count: u64,
    /// Whether the message header includes a reconciled control sum.
    pub has_control_sum: bool,
    /// Exact EUR minor units.
    pub cents: u64,
    /// Execution date in the document.
    pub date: Date,
    /// Local instrument for this group.
    pub instrument: Option<String>,
    /// Whether the document explicitly requests individual booking.
    pub separate_bookings: bool,
    /// Purpose codes supplied on the transactions.
    pub purposes: Vec<String>,
    /// Service level for this group.
    pub service: Option<String>,
}

/// Reports an unsupported or inconsistent document structure.
fn invalid() -> Error {
    Error::Protocol("invalid or unsupported credit transfer document")
}

/// Converts decimal euros without rounding, including trailing fractional zeros.
fn cents(value: Decimal) -> Result<u64, Error> {
    let shift = 2u32.checked_sub(value.scale()).ok_or_else(invalid)?;
    u64::try_from(value.mantissa())
        .ok()
        .and_then(|n| n.checked_mul(10u64.pow(shift)))
        .ok_or_else(invalid)
}

/// A proprietary value is not a standard code, even when spelled identically.
fn standard(code: &Code) -> Result<String, Error> {
    match code {
        Code::Standard(value) => Ok(value.clone()),
        Code::Proprietary(_) => Err(invalid()),
    }
}

impl Summary {
    /// Binds the debtor and reconciles declared totals against actual transfers.
    pub(crate) fn check(
        header: &Header,
        group: &Record,
        iban: &str,
        bic: Option<&str>,
    ) -> Result<Self, Error> {
        if group.debtor_account.iban() != Some(iban)
            || group.debtor_agent.bic.as_deref() != bic
            || group.method != Method::Transfer
        {
            return Err(invalid());
        }
        let Execution::Date(date) = group.execution else {
            return Err(invalid());
        };
        let count = u64::try_from(group.transactions.len()).map_err(|_| invalid())?;
        if count == 0
            || header.transaction_count != count
            || group.transaction_count.is_some_and(|n| n != count)
        {
            return Err(invalid());
        }
        let mut sum = 0u64;
        let mut purposes = Vec::new();
        for tx in &group.transactions {
            if tx.payment_type.is_some() || tx.amount.currency != Currency::EUR {
                return Err(invalid());
            }
            if let Some(purpose) = &tx.purpose {
                purposes.push(standard(purpose)?);
            }
            let value = cents(tx.amount.value)?;
            if value == 0 {
                return Err(invalid());
            }
            sum = sum.checked_add(value).ok_or_else(invalid)?;
        }
        for total in [header.control_sum, group.control_sum]
            .into_iter()
            .flatten()
        {
            if cents(total)? != sum {
                return Err(invalid());
            }
        }
        let ty = group.payment_type.as_ref();
        let service = match ty.map(|p| p.service_levels.as_slice()) {
            None | Some([]) => None,
            Some([code]) => Some(standard(code)?),
            _ => return Err(invalid()),
        };
        let instrument = ty
            .and_then(|p| p.local_instrument.as_ref())
            .map(standard)
            .transpose()?;
        Ok(Self {
            separate_bookings: group.batch_booking == Some(false),
            count,
            has_control_sum: header.control_sum.is_some(),
            cents: sum,
            date,
            purposes,
            instrument,
            service,
        })
    }
}

impl<'a> TransferDocument<'a> {
    /// Checks the format URN and requires one complete payment group.
    pub fn new(descriptor: &'a str, bytes: &'a [u8]) -> Result<Self, Error> {
        let doc = Self { descriptor, bytes };
        doc.parse()?;
        Ok(doc)
    }

    /// Returns the original format identifier.
    pub fn descriptor(&self) -> &'a str {
        self.descriptor
    }

    /// Returns the original unmodified document bytes.
    pub fn bytes(&self) -> &'a [u8] {
        self.bytes
    }

    /// Parses one bounded UTF-8 group and checks the trailer through EOF.
    pub(crate) fn parse(&self) -> Result<(Header, Record), Error> {
        if !supported_descriptor(self.descriptor) || self.bytes.len() > 16 * 1024 * 1024 {
            return Err(invalid());
        }
        let mut reader = Reader::new(self.bytes).map_err(|_| invalid())?;
        if reader.version().namespace() != self.descriptor {
            return Err(invalid());
        }
        let group = reader
            .records()
            .next()
            .ok_or_else(invalid)?
            .map_err(|_| invalid())?;
        if reader.records().next().is_some() {
            return Err(invalid());
        }
        Ok((reader.header().clone(), group))
    }

    /// Checks one payment group and derives totals from individual transactions.
    pub(crate) fn inspect(&self, iban: &str, bic: Option<&str>) -> Result<Summary, Error> {
        let (header, group) = self.parse()?;
        Summary::check(&header, &group, iban, bic)
    }

    /// Reads the unique creditor account and bank for a recipient-bound order.
    pub(super) fn recipient(&self) -> Result<(String, String), Error> {
        let (_, group) = self.parse()?;
        let [tx] = group.transactions.as_slice() else {
            return Err(invalid());
        };
        let iban = tx
            .creditor_account
            .as_ref()
            .and_then(|a| a.iban())
            .ok_or_else(invalid)?;
        let bic = tx
            .creditor_agent
            .as_ref()
            .and_then(|a| a.bic.as_ref())
            .ok_or_else(invalid)?;
        Ok((iban.to_owned(), bic.clone()))
    }

    /// Requires a single transaction on the supplied debtor account.
    pub fn single_account(&self, iban: &str, bic: Option<&str>) -> Result<(), Error> {
        if self.inspect(iban, bic)?.count != 1 {
            return Err(invalid());
        }
        Ok(())
    }
}
