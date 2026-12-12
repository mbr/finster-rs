//! Single-account balance enquiries (Messages C.2.1.2).

#[cfg(test)]
mod tests;

use std::{collections::HashSet, fmt};

use jiff::civil::Date;

use crate::{
    client::{
        Client, Error,
        capabilities::{AccountId, CapabilityError},
        operation::Operation,
        statements::inquiry_account,
    },
    field::{
        Amount, CurrencyCode, Iban, NationalAccount,
        business::sal::{Account, Balance, Side, Timestamp},
    },
    segments::{
        hi::{Hisal6, Hisal7, Hisal8, Hisals6, Hisals7, Hisals8},
        hk::{Hksal6, Hksal7, Hksal8},
    },
    transport::Transport,
    wire::ParsedSegment,
};

/// Signed amount at the bank's local reporting time.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DatedBalance {
    /// Whether the customer owes this amount.
    pub side: Side,
    /// Magnitude and currency, without rounding.
    pub amount: Amount,
    /// Bank-local timestamp of this balance.
    pub as_of: Timestamp,
}

impl From<Balance> for DatedBalance {
    fn from(b: Balance) -> Self {
        Self {
            side: b.side,
            amount: b.amount,
            as_of: b.as_of,
        }
    }
}

impl fmt::Display for DatedBalance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.side == Side::Debit {
            f.write_str("-")?;
        }
        let value = self.amount.value;
        let divisor = 10u64.pow(value.scale().into());
        write!(f, "{}", value.coefficient() / divisor)?;
        if value.scale() != 0 {
            write!(
                f,
                ".{:0width$}",
                value.coefficient() % divisor,
                width = usize::from(value.scale())
            )?;
        }
        write!(f, " {}", self.amount.currency)
    }
}

/// Current balance and the additional credit and liquidity information supplied.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BalanceReport {
    /// Identifiers actually returned by the bank.
    pub account: Account,
    /// Product description.
    pub product: String,
    /// Account currency.
    pub currency: CurrencyCode,
    /// Posted balance, independent of available funds.
    pub booked: DatedBalance,
    /// Balance of pending transactions.
    pub pending: Option<DatedBalance>,
    /// Agreed credit line.
    pub credit_line: Option<Amount>,
    /// Funds available for use.
    pub available: Option<Amount>,
    /// Funds already used.
    pub used: Option<Amount>,
    /// Overdraft beyond the available credit.
    pub overdraft: Option<Amount>,
    /// Posting timestamp, independent of reporting time.
    pub posted: Option<Timestamp>,
    /// Due date for a card account.
    pub due: Option<Date>,
    /// Amount subject to attachment at month change, if reported.
    pub attachable: Option<Amount>,
}

impl<T: Transport> Client<T> {
    /// Enquires about one account, negotiating the layout from this dialog's BPD.
    pub fn balance(
        &mut self,
        id: &AccountId,
    ) -> Operation<impl Future<Output = Result<BalanceReport, Error>>> {
        self.steps.clone().run(async move {
            self.ensure_active()?;
            let caps = self.capabilities();
            let version = caps.negotiate(id, "HKSAL", "HISALS", &[6, 7, 8])?;
            let params = caps
                .parameter("HISALS", version)
                .ok_or(CapabilityError::Unsupported)?;
            match version {
                6 => {
                    params.decode_as::<Hisals6>().map_err(Error::Decode)?;
                }
                7 => {
                    params.decode_as::<Hisals7>().map_err(Error::Decode)?;
                }
                8 => {
                    params.decode_as::<Hisals8>().map_err(Error::Decode)?;
                }
                _ => return Err(Error::Unsupported("balance version")),
            }
            let account = caps.account(id)?;
            let national = account.account.clone();
            let mut iban = account.iban.clone();
            let currency = account.currency;
            self.preflight_authorization("HKSAL")?;
            let address = if version == 6 {
                Account::National(
                    national
                        .clone()
                        .ok_or(CapabilityError::MissingIdentifiers)?,
                )
            } else {
                let address = inquiry_account(&self.account_identifiers(id).await?)?;
                if let Some(i) = address.international() {
                    iban = Some(i.iban.clone());
                }
                address
            };
            let mut continuation = None;
            let mut received = HashSet::new();
            let mut report = None;
            loop {
                let page = match version {
                    6 => {
                        self.exchange(Hksal6 {
                            account: address
                                .national()
                                .ok_or(CapabilityError::MissingIdentifiers)?
                                .clone(),
                            all_accounts: false,
                            max_entries: None,
                            continuation,
                        })
                        .await?
                    }
                    7 => {
                        self.exchange(Hksal7 {
                            account: address.clone(),
                            all_accounts: false,
                            max_entries: None,
                            continuation,
                        })
                        .await?
                    }
                    _ => {
                        self.exchange(Hksal8 {
                            account: address.clone(),
                            all_accounts: false,
                            max_entries: None,
                            continuation,
                        })
                        .await?
                    }
                };
                for seg in page.data.iter().filter(|s| s.seg_type() == "HISAL") {
                    let item = decode(seg, version)?;
                    if report.is_some()
                        || !matches_account(&item.account, national.as_ref(), iban.as_ref())
                        || currency.is_some_and(|c| c != item.currency)
                    {
                        return Err(Error::Protocol("unexpected balance report"));
                    }
                    report = Some(item);
                }
                if page.codes.iter().any(|c| c.message.code() == "3000") {
                    return Err(Error::Protocol("partial balance without continuation"));
                }
                continuation = super::pages::next(&page, &mut received, 64)?;
                if continuation.is_none() {
                    break;
                }
            }
            report.ok_or(Error::Protocol("missing balance report"))
        })
    }
}

/// Matches each comparable identifier and requires at least one match.
fn matches_account(
    account: &Account,
    national: Option<&NationalAccount>,
    iban: Option<&Iban>,
) -> bool {
    let n = account
        .national()
        .zip(national)
        .map(|(n, expected)| n == expected);
    let i = account.international().zip(iban).map(|(i, b)| &i.iban == b);
    ![n, i].contains(&Some(false)) && [n, i].contains(&Some(true))
}

/// Converts all supported layouts to the same signed and dated report.
fn decode(seg: &ParsedSegment, version: u16) -> Result<BalanceReport, Error> {
    let (account, r, attachable) = match version {
        6 => {
            let b = seg.decode_as::<Hisal6>().map_err(Error::Decode)?;
            (Account::National(b.account), b.report, None)
        }
        7 => {
            let b = seg.decode_as::<Hisal7>().map_err(Error::Decode)?;
            (b.account, b.report, None)
        }
        8 => {
            let b = seg.decode_as::<Hisal8>().map_err(Error::Decode)?;
            (b.account, b.report, b.attachable)
        }
        _ => return Err(Error::Unsupported("balance version")),
    };
    Ok(BalanceReport {
        account,
        product: r.product,
        currency: r.currency,
        booked: r.booked.into(),
        pending: r.pending.map(Into::into),
        credit_line: r.credit_line,
        available: r.available,
        used: r.used,
        overdraft: r.overdraft,
        posted: r.posted,
        due: r.due,
        attachable,
    })
}
