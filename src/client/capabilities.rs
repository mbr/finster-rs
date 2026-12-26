//! Bank and user parameters of an initialized dialog (Formals B.2, D and E).
//!
//! Revisions identify complete parameter sets, not segment layouts. Login
//! may reuse BPD from synchronization, but always requests fresh UPD. A UPD
//! returned at revision zero is valid only in its dialog.

#[cfg(test)]
mod tests;

use std::{collections::BTreeMap, fmt};

use crate::{
    field::{CountryCode, administration::parameters::UnlistedTransactions},
    segments::hi::{Hibpa3, Hikazs5, Hikim2, Hipins1, Hirmg2, Hirms2, Hiupa4, Hiupd6},
    wire::ParsedSegment,
};

/// Recognizes bank parameters bound to the processing-preparation request.
/// Association and bilateral job parameters remain opaque.
pub(crate) fn is_bpd_parameter(seg: &ParsedSegment, settings_reference: u16) -> bool {
    let name = seg.seg_type();
    // The parser already checked the reserved initial and wire alphabet.
    seg.reference() == Some(settings_reference)
        && (matches!(name, "HIBPA" | "HIKOM" | "HISHV" | "HIKPV")
            || (name.as_bytes().get(1) == Some(&b'I')
                && name.ends_with('S')
                && name.chars().count() == 6))
}

/// Opaque handle valid only within the snapshot that enumerated the account.
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub struct AccountId {
    /// Per-snapshot nonce prevents accidental use after a new login.
    snapshot: u128,
    /// Position in the account directory.
    index: usize,
}

impl fmt::Debug for AccountId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("AccountId").field(&self.index).finish()
    }
}

/// Failure resolving capabilities before sending a business request.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum CapabilityError {
    /// The handle does not belong to this dialog.
    #[error("account not in the current snapshot")]
    UnknownAccount,
    /// No locally supported version is advertised.
    #[error("no supported parameter version advertised")]
    Unsupported,
    /// The UPD explicitly disallows this request.
    #[error("order not allowed by user parameters")]
    Forbidden,
    /// More than one signature would be required.
    #[error("multiple signatures required")]
    MultipleSignatures,
    /// Advertised parameters cannot be interpreted safely.
    #[error("invalid or ambiguous parameter data")]
    InvalidParameters,
    /// The account lacks identifiers required by the job.
    #[error("required account identifiers unavailable")]
    MissingIdentifiers,
}

/// Local interpretation of the UPD, independent of BPD job availability.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PermissionStatus {
    /// A UPD entry permits the order with this many signatures.
    Listed(u16),
    /// The bank alone can decide; absence is not a prohibition.
    CheckOnline,
    /// The UPD excludes orders not explicitly listed.
    Forbidden,
}

impl PermissionStatus {
    /// Applies the client's single-signature restriction to a UPD decision.
    fn check(self) -> Result<(), CapabilityError> {
        match self {
            Self::Listed(n) if n > 1 => Err(CapabilityError::MultipleSignatures),
            Self::Forbidden => Err(CapabilityError::Forbidden),
            _ => Ok(()),
        }
    }
}

/// Complete parameter data supplied in one initialization response.
#[derive(Clone, Default)]
pub struct Capabilities {
    /// Unique scope for handles issued under this snapshot.
    snapshot: u128,
    /// User-specific security functions from initialization feedback 3920.
    functions: Option<Vec<u16>>,
    /// General BPD header.
    bank: Option<Hibpa3>,
    /// General UPD header.
    user: Option<Hiupa4>,
    /// Account-bound permissions and identifiers.
    accounts: Vec<(AccountId, Hiupd6)>,
    /// Account-independent permission records, not accounts.
    general: Vec<Hiupd6>,
    /// Individually versioned BPD job declarations.
    jobs: BTreeMap<String, BTreeMap<u16, Vec<ParsedSegment>>>,
}

impl fmt::Debug for Capabilities {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Capabilities")
            .field("accounts", &self.accounts.len())
            .field("parameters", &self.jobs.len())
            .finish_non_exhaustive()
    }
}

impl Capabilities {
    /// Reads the returned revisions and indexes each advertised job version.
    pub fn from_init(segments: &[ParsedSegment]) -> Result<Self, CapabilityError> {
        // The signed client initialization sends HKIDN:3 followed by HKVVB:4.
        Self::from_init_for(segments, 4)
    }

    /// Reads parameters bound to the given processing-preparation segment.
    pub fn from_init_for(segments: &[ParsedSegment], vvb: u16) -> Result<Self, CapabilityError> {
        let snapshot = rand::random();
        let mut data = Self {
            snapshot,
            ..Self::default()
        };
        for seg in segments {
            let name = seg.seg_type();
            let is_job = name.starts_with("HI") && name.ends_with('S') && name.chars().count() == 6;
            if (is_job || matches!(name, "HIBPA" | "HIUPA" | "HIUPD"))
                && seg.reference() != Some(vvb)
            {
                return Err(CapabilityError::InvalidParameters);
            }
            match name {
                "HIRMG" | "HIRMS" => {
                    let entries = match name {
                        "HIRMG" => seg.decode_as::<Hirmg2>().map(|r| r.entries),
                        _ => seg.decode_as::<Hirms2>().map(|r| r.entries),
                    }
                    .map_err(|_| CapabilityError::InvalidParameters)?;
                    for entry in entries.into_iter().filter(|e| e.message.code() == "3920") {
                        if seg.reference() != Some(vvb)
                            || data.functions.is_some()
                            || !(1..=10).contains(&entry.parameters.len())
                        {
                            return Err(CapabilityError::InvalidParameters);
                        }
                        let mut functions = Vec::new();
                        for s in entry.parameters {
                            let v = s
                                .parse::<u16>()
                                .map_err(|_| CapabilityError::InvalidParameters)?;
                            if s.len() != 3
                                || !matches!(v, 900..=997 | 999)
                                || functions.contains(&v)
                            {
                                return Err(CapabilityError::InvalidParameters);
                            }
                            functions.push(v);
                        }
                        data.functions = Some(functions);
                    }
                }
                "HIBPA" if data.bank.is_none() => {
                    data.bank = Some(
                        seg.decode_as::<Hibpa3>()
                            .map_err(|_| CapabilityError::InvalidParameters)?,
                    )
                }
                "HIKIM" => {
                    seg.decode_as::<Hikim2>()
                        .map_err(|_| CapabilityError::InvalidParameters)?;
                }
                "HIUPA" if data.user.is_none() => {
                    data.user = Some(
                        seg.decode_as::<Hiupa4>()
                            .map_err(|_| CapabilityError::InvalidParameters)?,
                    )
                }
                "HIBPA" | "HIUPA" => return Err(CapabilityError::InvalidParameters),
                "HIUPD" => {
                    let row = seg
                        .decode_as::<Hiupd6>()
                        .map_err(|_| CapabilityError::InvalidParameters)?;
                    if row.account.is_some() || row.iban.is_some() {
                        data.accounts.push((
                            AccountId {
                                snapshot,
                                index: data.accounts.len(),
                            },
                            row,
                        ));
                    } else {
                        data.general.push(row);
                    }
                }
                name if is_job => {
                    let layout = data
                        .jobs
                        .entry(name.to_owned())
                        .or_default()
                        .entry(seg.version())
                        .or_default();
                    if !layout.is_empty() && name != "HITANS" {
                        return Err(CapabilityError::InvalidParameters);
                    }
                    layout.push(seg.clone());
                }
                _ => {}
            }
        }
        Ok(data)
    }

    /// Checks the origin and completeness of a finished German PIN/TAN login.
    /// A permission discovery or an intermediate TAN reply is not a full login.
    pub(crate) fn validate_login(
        &self,
        bank_code: &str,
        user_id: &str,
    ) -> Result<(), CapabilityError> {
        if self.bank.as_ref().is_some_and(|p| {
            p.bank.country != CountryCode::GERMANY
                || p.bank.code.as_deref() != Some(bank_code)
                || !p.versions.contains(&300)
        }) || self.user.as_ref().is_some_and(|p| p.user_id != user_id)
            || (self.bank.is_none() && !self.jobs.is_empty())
            || (self.user.is_none() && (!self.accounts.is_empty() || !self.general.is_empty()))
        {
            return Err(CapabilityError::InvalidParameters);
        }
        Ok(())
    }

    /// Reuses only the bank parameters whose revision was sent in HKVVB.
    pub(crate) fn retain_unchanged_bpd(&mut self, cached: Self) {
        if !self.has_bpd() && cached.bpd_version() != 0 {
            self.bank = cached.bank;
            self.jobs = cached.jobs;
        }
    }

    /// Identifies this dialog's parameter and permission scope.
    pub(crate) fn snapshot_id(&self) -> u128 {
        self.snapshot
    }
    /// Distinguishes a missing BPD header from a zero revision.
    pub fn has_bpd(&self) -> bool {
        self.bank.is_some()
    }
    /// Returns the bank's message-size limit in bytes, excluding unlimited zero.
    pub fn max_message_size(&self) -> Option<usize> {
        self.bank
            .as_ref()?
            .max_message_size
            .filter(|s| *s != 0)
            .map(|kib| usize::from(kib) * 1024)
    }
    /// Returns the security functions permitted to this user (PIN/TAN B.3).
    pub fn allowed_functions(&self) -> Option<&[u16]> {
        self.functions.as_deref()
    }
    /// Returns the BPD content revision, not the HIBPA segment version.
    pub fn bpd_version(&self) -> u16 {
        self.bank.as_ref().map_or(0, |p| p.bpd_version)
    }
    /// Returns the UPD content revision, including dialog-local revision zero.
    pub fn upd_version(&self) -> u16 {
        self.user.as_ref().map_or(0, |p| p.upd_version)
    }
    /// Iterates accounts in bank order, retaining the supplied account details.
    pub fn accounts(&self) -> impl Iterator<Item = (&AccountId, &Hiupd6)> {
        self.accounts.iter().map(|(id, a)| (id, a))
    }
    /// Looks up a previously enumerated account in the active snapshot.
    pub fn account(&self, id: &AccountId) -> Result<&Hiupd6, CapabilityError> {
        self.accounts
            .get(id.index)
            .filter(|(k, _)| k == id)
            .map(|(_, a)| a)
            .ok_or(CapabilityError::UnknownAccount)
    }
    /// Borrows all advertised layouts for one BPD segment family.
    pub fn parameters<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a ParsedSegment> {
        self.jobs
            .get(name)
            .into_iter()
            .flat_map(|versions| versions.values())
            .flatten()
    }
    /// Borrows a versioned declaration without discarding job-specific fields.
    pub fn parameter(&self, name: &str, version: u16) -> Option<&ParsedSegment> {
        self.jobs.get(name)?.get(&version)?.first()
    }
    /// Selects the highest mutually supported version by its BPD declaration.
    pub fn negotiate_bank(
        &self,
        parameter: &str,
        supported: &[u16],
    ) -> Result<u16, CapabilityError> {
        let v = supported
            .iter()
            .copied()
            .filter(|v| self.parameter(parameter, *v).is_some())
            .max()
            .ok_or(CapabilityError::Unsupported)?;
        let segment = self
            .parameter(parameter, v)
            .ok_or(CapabilityError::Unsupported)?;
        let scalar = |index| match segment.deg(index) {
            Some([value]) if !segment.is_binary(index, 0) => Some(value.as_slice()),
            _ => None,
        };
        // HBCI 2.2 IV.6 places the job-specific group where FinTS has a class.
        if (parameter, v) == ("HIKAZS", 5) {
            segment
                .decode_as::<Hikazs5>()
                .map_err(|_| CapabilityError::InvalidParameters)?;
        } else if !matches!(scalar(2), Some(b"0" | b"1" | b"2" | b"3" | b"4")) {
            return Err(CapabilityError::InvalidParameters);
        }
        let count = scalar(0).ok_or(CapabilityError::InvalidParameters)?;
        if count.is_empty()
            || count.len() > 3
            || !count.iter().all(u8::is_ascii_digit)
            || count.len() > 1 && count[0] == b'0'
        {
            return Err(CapabilityError::InvalidParameters);
        }
        if count == b"0" {
            return Err(CapabilityError::Unsupported);
        }
        match scalar(1) {
            Some(b"0" | b"1") => Ok(v),
            Some(b"2" | b"3") => Err(CapabilityError::MultipleSignatures),
            _ => Err(CapabilityError::InvalidParameters),
        }
    }
    /// Checks the UPD before selecting a version for an account-bound job.
    pub fn negotiate(
        &self,
        id: &AccountId,
        order: &str,
        parameter: &str,
        supported: &[u16],
    ) -> Result<u16, CapabilityError> {
        self.check_account(id, order)?;
        self.negotiate_bank(parameter, supported)
    }
    /// Checks non-account permissions before choosing a supported BPD version.
    pub fn negotiate_general(
        &self,
        order: &str,
        parameter: &str,
        supported: &[u16],
    ) -> Result<u16, CapabilityError> {
        self.check_general(order)?;
        self.negotiate_bank(parameter, supported)
    }
    /// Returns the account-specific UPD decision, preserving online-only status.
    pub fn account_permission(
        &self,
        id: &AccountId,
        order: &str,
    ) -> Result<PermissionStatus, CapabilityError> {
        Ok(self.permission(std::iter::once(self.account(id)?), order))
    }
    /// Rejects explicit prohibitions; online-only decisions remain the bank's.
    pub fn check_account(&self, id: &AccountId, order: &str) -> Result<(), CapabilityError> {
        self.account_permission(id, order)?.check()
    }
    /// Tests for explicit presence in the non-account UPD entries.
    pub fn general_listed(&self, order: &str) -> bool {
        matches!(
            self.permission(self.general.iter(), order),
            PermissionStatus::Listed(_)
        )
    }
    /// Checks explicit signature requirements for orders without account scope.
    /// Formals E.1 exempts these jobs from the account entitlement check;
    /// jobs requiring an explicit listing must check [`Self::general_listed`].
    pub fn check_general(&self, order: &str) -> Result<(), CapabilityError> {
        match self.permission(self.general.iter(), order) {
            PermissionStatus::Forbidden => Ok(()),
            status => status.check(),
        }
    }
    /// Applies signature counts and the UPD unlisted-order policy.
    fn permission<'a>(
        &self,
        rows: impl Iterator<Item = &'a Hiupd6>,
        order: &str,
    ) -> PermissionStatus {
        if let Some(n) = rows
            .flat_map(|r| &r.permissions)
            .filter(|p| p.transaction == order)
            .map(|p| p.signatures)
            .max()
        {
            PermissionStatus::Listed(n)
        } else if self
            .user
            .as_ref()
            .is_some_and(|p| p.unlisted == UnlistedTransactions::Forbidden)
        {
            PermissionStatus::Forbidden
        } else {
            PermissionStatus::CheckOnline
        }
    }
    /// Returns `None` without PIN/TAN parameters; an unlisted job in an
    /// advertised list is unsupported, not implicitly TAN-free.
    pub fn tan_required(&self, order: &str) -> Result<Option<bool>, CapabilityError> {
        let Some(p) = self.parameter("HIPINS", 1) else {
            return Ok(None);
        };
        let rules = p
            .decode_as::<Hipins1>()
            .map_err(|_| CapabilityError::InvalidParameters)?;
        let mut matches = rules.orders.iter().filter(|p| p.segment == order);
        let rule = matches
            .next()
            .ok_or(CapabilityError::Unsupported)?
            .tan_required;
        if matches.next().is_some() {
            return Err(CapabilityError::InvalidParameters);
        }
        Ok(Some(rule))
    }
}
