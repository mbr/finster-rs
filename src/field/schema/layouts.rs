//! Composite field layouts and business payload codecs from the FinTS tables.

use jiff::civil::{Date, Time};

use super::{
    Error, VirtualDate,
    codes::{
        CustomerDecision, DirectDebitReturnReason, MaturityInstruction, ReceiptStatus,
        ScheduleUnit, SepaCancellation, StatementFormat, ThirdPartyRole,
    },
};
use crate::{
    field::{
        Amount, BankId, Bic, CountryCode, CurrencyCode, Decimal, Iban, NationalAccount,
        job::SecurityClass,
    },
    segments::{SegmentPayload, hi, hk},
    wire::writer::{MessageWriter, WriteError},
};

/// Associates a schema table with its versioned header policy.
macro_rules! payload {
    ($name:path, $code:literal, $ver:literal, $reference:literal) => {
        impl SegmentPayload for $name {
            const TYPE: &'static str = $code;
            const VERSION: u16 = $ver;

            fn accepts_reference(reference: Option<u16>) -> bool {
                reference.is_some() == $reference
            }
        }
        impl $name {
            /// Validates and appends the segment with the supplied header.
            pub fn encode(
                &self,
                out: &mut MessageWriter<'_>,
                number: u16,
                reference: Option<u16>,
            ) -> Result<(), WriteError> {
                out.write_payload(number, reference, self)
            }
        }
    };
}

/// Declares the field types and their wire order together.
macro_rules! record {
    ($(#[$record_attr:meta])* $name:ident, $($(#[$attr:meta])* $field:ident: $ty:ty,)*) => {
        $(#[$record_attr])*
        #[doc = concat!("Decoded `", stringify!($name), "` table.")]
        pub struct $name {
            $(#[doc = concat!("Table field `", stringify!($field), "`.")]
            $(#[$attr])*
            pub $field: $ty,)*
        }
    };
}

use super::{value_cursor, value_scalar};
use crate::serde::value;

/// Maps a checked table to its physical positions without handling a header.
trait ValueRecord: Sized {
    /// Collects either body groups or flattened components.
    type Writer: Default;
    /// Reads fields at the current position in declaration order.
    fn read_value(c: &mut value_cursor::Cursor<'_>) -> Result<Self, Error>;
    /// Writes fields in declaration order, deferring optional gaps.
    fn write_value(&self, out: &mut Self::Writer) -> Result<(), Error>;
}

/// Selects the contextual reader for a single occurrence.
macro_rules! value_reader {
    (group($ty:ident)) => { <$ty as ValueRecord>::read_value };
    (scalar($read:ident, $write:ident $(.$access:ident)?, $($arg:expr),+)) => {
        |c| value_scalar::decode::$read(c.element()?, $($arg),+)
    };
}

/// Appends a single occurrence at the appropriate separator depth.
macro_rules! value_put {
    ($out:ident, $put:ident, $v:expr, group($ty:ident)) => {
        $out.$put(|g| <$ty as ValueRecord>::write_value($v, g))
    };
    ($out:ident, $put:ident, $v:expr, scalar($read:ident, $write:ident $(.$access:ident)?, $($arg:expr),+)) => {
        $out.$put(|g| g.push(value_scalar::encode::$write(($v)$(.$access())?, $($arg),+)?))
    };
}

/// Retains unused fixed-capacity positions only before another field.
macro_rules! value_pad {
    (slots, $out:ident, $unused:expr, $width:expr) => {
        $out.skip(($unused) * $width)
    };
    (list, $out:ident, $unused:expr, $width:expr) => {};
}

/// Applies the field's cardinality and width before writing its occurrences.
macro_rules! value_field {
    ($out:ident, $field:expr, required($width:expr) $put:ident $($codec:tt)+) => {
        value_put!($out, $put, &$field, $($codec)+)?;
    };
    ($out:ident, $field:expr, optional($width:expr) $put:ident $($codec:tt)+) => {
        if let Some(v) = &$field {
            value_put!($out, $put, v, $($codec)+)?;
        } else {
            $out.skip($width);
        }
    };
    ($out:ident, $field:expr, $method:ident($width:expr, $lo:expr, $hi:expr) $put:ident $($codec:tt)+) => {
        value_cursor::count($field.len(), $lo, $hi)?;
        for v in &$field {
            value_put!($out, $put, v, $($codec)+)?;
        }
        value_pad!($method, $out, $hi - $field.len(), $width);
    };
}

/// Implements both directions from one description of field order and constraints.
macro_rules! value_record {
    ($name:path, $writer:ident, $(
        $field:ident: $method:ident($($pos:expr),+) $put:ident $kind:ident($($arg:tt)*);
    )*) => {
        impl ValueRecord for $name {
            type Writer = value_cursor::$writer;
            fn read_value(c: &mut value_cursor::Cursor<'_>) -> Result<Self, Error> {
                let _ = &c;
                Ok(Self { $($field: c.$method($($pos),+, value_reader!($kind($($arg)*)))?,)* })
            }
            fn write_value(&self, out: &mut Self::Writer) -> Result<(), Error> {
                let _ = &out;
                $(value_field!(out, self.$field, $method($($pos),+) $put $kind($($arg)*));)*
                Ok(())
            }
        }
    };
}

/// Delegates the Serde boundary to a physical container of the appropriate depth.
macro_rules! value_serde {
    ($name:path, $physical:ident, $cursor:ident) => {
        impl ::serde::Serialize for $name {
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                let mut out = <Self as ValueRecord>::Writer::default();
                self.write_value(&mut out)
                    .map_err(::serde::ser::Error::custom)?;
                ::serde::Serialize::serialize(&out.finish(), serializer)
            }
        }
        impl<'de> ::serde::Deserialize<'de> for $name {
            fn deserialize<D: ::serde::Deserializer<'de>>(
                deserializer: D,
            ) -> Result<Self, D::Error> {
                let physical =
                    <value::$physical as ::serde::Deserialize>::deserialize(deserializer)?;
                let mut c = value_cursor::Cursor::$cursor(&physical);
                let value = Self::read_value(&mut c).map_err(::serde::de::Error::custom)?;
                c.finish().map_err(::serde::de::Error::custom)?;
                Ok(value)
            }
        }
    };
}

/// Maps one group-valued field of a fixed-arity segment at the Serde boundary.
pub(crate) trait FixedField {
    /// Typed value of a present occurrence.
    type Item;
    /// A scalar for simple rows, a physical group for composite fields.
    type Wire: ::serde::Serialize + ::serde::de::DeserializeOwned;
    /// Checks the field's domain and local constraints.
    fn read(wire: Self::Wire) -> Result<Self::Item, Error>;
    /// Applies canonical formatting and checks the same local constraints.
    fn write(v: &Self::Item) -> Result<Self::Wire, Error>;

    /// Reads a mandatory position.
    fn required<'de, D: ::serde::Deserializer<'de>>(d: D) -> Result<Self::Item, D::Error> {
        let g = ::serde::Deserialize::deserialize(d)?;
        Self::read(g).map_err(::serde::de::Error::custom)
    }
    /// Reads an optional position without treating an empty frame as absent.
    fn optional<'de, D: ::serde::Deserializer<'de>>(d: D) -> Result<Option<Self::Item>, D::Error> {
        let g = <Option<Self::Wire> as ::serde::Deserialize>::deserialize(d)?;
        g.map(Self::read)
            .transpose()
            .map_err(::serde::de::Error::custom)
    }
    /// Emits a mandatory position.
    fn put<S: ::serde::Serializer>(v: &Self::Item, s: S) -> Result<S::Ok, S::Error> {
        let g = Self::write(v).map_err(::serde::ser::Error::custom)?;
        ::serde::Serialize::serialize(&g, s)
    }
    /// Emits an optional position, leaving omission handling to the serializer.
    fn maybe<S: ::serde::Serializer>(v: &Option<Self::Item>, s: S) -> Result<S::Ok, S::Error> {
        match v {
            Some(v) => Self::put(v, s),
            None => s.serialize_none(),
        }
    }
}

/// Defines one occurrence codec, shared across matching field descriptions.
macro_rules! fixed_field {
    ($name:ident, $ty:ty, text scalar($read:ident, $write:ident $(.$access:ident)?, $($arg:expr),+)) => {
        pub(crate) struct $name;
        impl FixedField for $name {
            type Item = $ty;
            type Wire = String;
            fn read(s: String) -> Result<Self::Item, Error> {
                value_scalar::decode::$read(&value::Element::Text(s), $($arg),+)
            }
            fn write(v: &Self::Item) -> Result<String, Error> {
                match value_scalar::encode::$write(v$(.$access())?, $($arg),+)? {
                    value::Element::Text(s) => Ok(s),
                    _ => Err(Error("expected text")),
                }
            }
        }
    };
    ($name:ident, $ty:ty, $put:ident $kind:ident($($arg:tt)*)) => {
        pub(crate) struct $name;
        impl FixedField for $name {
            type Item = $ty;
            type Wire = value::Group;
            fn read(group: value::Group) -> Result<Self::Item, Error> {
                if group.0.iter().all(|v| matches!(v, value::Element::Omitted)) {
                    return Err(Error("empty group"));
                }
                let mut c = value_cursor::Cursor::group(&group);
                let read: fn(&mut value_cursor::Cursor<'_>) -> Result<Self::Item, Error> = value_reader!($kind($($arg)*));
                let v = read(&mut c)?;
                c.finish()?;
                Ok(v)
            }
            fn write(v: &Self::Item) -> Result<value::Group, Error> {
                let mut out = value_cursor::Group::default();
                value_put!(out, $put, v, $kind($($arg)*))?;
                Ok(out.finish())
            }
        }
    };
}

fixed_field!(RowHiaoms2MaximaleAnzahlAuftraege, u64, text scalar(num, num, 1, 3, &[]));
fixed_field!(RowHiaoms2AnzahlSignaturenMindestens, u64, text scalar(num, num, 1, 1, &["0", "1", "2", "3"]));
fixed_field!(RowHiaoms2Sicherheitsklasse, SecurityClass, text scalar(parsed, an.as_str, 1, 1, &["0", "1", "2", "3", "4"]));
fixed_field!(RowHiaoms2ParameterAuslandsueberweisungOhneMeldeteil, ParameterAuslandsueberweisungOhneMeldeteilV2, put group(ParameterAuslandsueberweisungOhneMeldeteilV2));
fixed_field!(RowHiape1Dokumentid, String, text scalar(an, an, 1, 256, &[]));
fixed_field!(RowHiapn1Bestaetigungstext, String, text scalar(an, an, 1, 65535, &[]));
fixed_field!(RowHiapn1Bestaetigungscode, Vec<u8>, put scalar(bin, bin, 0, usize::MAX, &[]));
fixed_field!(RowHiapn1Auftragsreferenz, String, text scalar(an, an, 1, 35, &[]));
fixed_field!(RowHiaubs6ParameterAuslandsueberweisung, ParameterAuslandsueberweisungV1, put group(ParameterAuslandsueberweisungV1));
fixed_field!(RowHiaubs8ParameterAuslandsueberweisung, ParameterAuslandsueberweisungV2, put group(ParameterAuslandsueberweisungV2));
fixed_field!(RowHiazk2Kartenart, u64, text scalar(num, num, 1, 2, &[]));
fixed_field!(RowHiazk2Kartennummer, String, text scalar(an, an, 1, 30, &[]));
fixed_field!(RowHiazk2GueltigAb, Date, text scalar(dat, dat, 8, 8, &[]));
fixed_field!(RowHiazk2Kartenlimit, Amount, put group(Amount));
fixed_field!(RowHiazk2Bemerkungen, String, put scalar(txt, txt, 1, 2048, &[]));
fixed_field!(RowHibbs1KontoverbindungInternational, KontoverbindungInternationalV1, put group(KontoverbindungInternationalV1));
fixed_field!(RowHibbs1Auftragsidentifikation, String, text scalar(an, an, 1, 99, &[]));
fixed_field!(RowHibbs2Sepaccode, SepaCancellation, text scalar(parsed, an.as_str, 1, 1, &["1", "2", "3"]));
fixed_field!(RowHibbs2StatusSepaauftrag, String, text scalar(an, an, 1, 1, &["1", "2", "3", "4", "5"]));
fixed_field!(RowHibbss2ParameterBestandTerminierterSepafirmeneinzellastschriften, ParameterBestandTerminierterSepafirmeneinzellastschriftenV2, put group(ParameterBestandTerminierterSepafirmeneinzellastschriftenV2));
fixed_field!(RowHibmb1AnzahlDerAuftraege, u64, text scalar(num, num, 1, 6, &[]));
fixed_field!(RowHibmes1ParameterTerminierteSepafirmensammellastschriftEinreichen, ParameterTerminierteSepafirmensammellastschriftEinreichenV1, put group(ParameterTerminierteSepafirmensammellastschriftEinreichenV1));
fixed_field!(RowHibmes2ParameterTerminierteSepafirmensammellastschriftEinreichen, ParameterTerminierteSepafirmensammellastschriftEinreichenV2, put group(ParameterTerminierteSepafirmensammellastschriftEinreichenV2));
fixed_field!(RowHibsas1ParameterTerminierteSepafirmeneinzellastschriftAendern, ParameterTerminierteSepafirmeneinzellastschriftAendernV1, put group(ParameterTerminierteSepafirmeneinzellastschriftAendernV1));
fixed_field!(RowHibses1ParameterTerminierteSepafirmeneinzellastschriftEinreichen, ParameterTerminierteSepafirmeneinzellastschriftEinreichenV1, put group(ParameterTerminierteSepafirmeneinzellastschriftEinreichenV1));
fixed_field!(RowHibses2ParameterTerminierteSepafirmeneinzellastschriftEinreichen, ParameterTerminierteSepafirmeneinzellastschriftEinreichenV2, put group(ParameterTerminierteSepafirmeneinzellastschriftEinreichenV2));
fixed_field!(RowHibsls1ParameterLoeschungTerminierterSepafirmeneinzellastschriften, ParameterLoeschungTerminierterSepafirmeneinzellastschriftV1, put group(ParameterLoeschungTerminierterSepafirmeneinzellastschriftV1));
fixed_field!(RowHibvb1RedirectUrl, String, text scalar(an, an, 1, 2000, &[]));
fixed_field!(RowHibves1ParameterEpaymentvertragEntsperrenStatusAendern, ParameterEpaymentvertragEntsperrenStatusAendernV1, put group(ParameterEpaymentvertragEntsperrenStatusAendernV1));
fixed_field!(RowHibvps1ParameterEpaymentvertragAenderungPasswort, ParameterEpaymentvertragAenderungPasswortV1, put group(ParameterEpaymentvertragAenderungPasswortV1));
fixed_field!(RowHibvrs1ParameterEpaymentvertragRegistrierung, ParameterEpaymentvertragRegistrierungV1, put group(ParameterEpaymentvertragRegistrierungV1));
fixed_field!(RowHibvss1ParameterAbfrageEpaymentstatus, ParameterAbfrageEpaymentstatusV1, put group(ParameterAbfrageEpaymentstatusV1));
fixed_field!(RowHicans7ParameterKontoumsaetzeNeuCamt, ParameterKontoumsaetzeNeuCamtV1, put group(ParameterKontoumsaetzeNeuCamtV1));
fixed_field!(RowHiccms1ParameterSepasammelueberweisung, ParameterSepasammelueberweisungV1, put group(ParameterSepasammelueberweisungV1));
fixed_field!(RowHicda1Dauerauftragdetails, DauerauftragdetailsV3, put group(DauerauftragdetailsV3));
fixed_field!(RowHicda1Aussetzung, AussetzungV3, put group(AussetzungV3));
fixed_field!(RowHicdas1ParameterSepadauerauftragsaenderungsvormerkungen, ParameterSepadauerauftragsaenderungsvormerkungenV1, put group(ParameterSepadauerauftragsaenderungsvormerkungenV1));
fixed_field!(RowHicdbs1ParameterSepadauerauftragsbestand, ParameterSepadauerauftragsbestandV1, put group(ParameterSepadauerauftragsbestandV1));
fixed_field!(RowHicdes1ParameterSepadauerauftragEinrichten, ParameterSepadauerauftragEinrichtenV1, put group(ParameterSepadauerauftragEinrichtenV1));
fixed_field!(RowHicdns1ParameterSepadauerauftragAendern, ParameterSepadauerauftragAendernV1, put group(ParameterSepadauerauftragAendernV1));
fixed_field!(RowHicdus1ParameterSepadauerauftragAussetzen, ParameterSepadauerauftragAussetzenV1, put group(ParameterSepadauerauftragAussetzenV1));
fixed_field!(RowHicmes1ParameterTerminierteSepasammelueberweisungEinreichen, ParameterTerminierteSepasammelueberweisungEinreichenV1, put group(ParameterTerminierteSepasammelueberweisungEinreichenV1));
fixed_field!(RowHicmus1ParameterSammeleilzahlung, ParameterSammeleilzahlungV1, put group(ParameterSammeleilzahlungV1));
fixed_field!(RowHicsbs2ParameterBestandTerminierterSepaueberweisungen, ParameterBestandTerminierterSepaueberweisungenV2, put group(ParameterBestandTerminierterSepaueberweisungenV2));
fixed_field!(RowHicsus1ParameterEilzahlung, ParameterEilzahlungV1, put group(ParameterEilzahlungV1));
fixed_field!(RowHictas1ParameterAusloesenVonCtransaktionen, ParameterAusloesenVonCtransaktionenV1, put group(ParameterAusloesenVonCtransaktionenV1));
fixed_field!(RowHictds1ParameterAuftragsdetailsFuerCtransaktionen, ParameterAuftragsdetailsFuerCtransaktionenV1, put group(ParameterAuftragsdetailsFuerCtransaktionenV1));
fixed_field!(RowHicums1ParameterSepaueberweisungAufEinEmpfaengerkonto, ParameterSepaueberweisungAufEinEmpfaengerkontoV1, put group(ParameterSepaueberweisungAufEinEmpfaengerkontoV1));
fixed_field!(RowHidbss2ParameterBestandTerminierterSepaeinzellastschriften, ParameterBestandTerminierterSepaeinzellastschriftenV2, put group(ParameterBestandTerminierterSepaeinzellastschriftenV2));
fixed_field!(RowHidda1Sepadauereinzellastschriftdetails, SepadauereinzellastschriftdetailsV1, put group(SepadauereinzellastschriftdetailsV1));
fixed_field!(RowHiddas1ParameterSepadauereinzellastschriftaenderungsvormerkungen, ParameterSepadauereinzellastschriftaenderungsvormerkungenAbrufenV1, put group(ParameterSepadauereinzellastschriftaenderungsvormerkungenAbrufenV1));
fixed_field!(RowHiddbs1ParameterSepadauereinzellastschriftbestand, ParameterSepadauereinzellastschriftbestandAbrufenV1, put group(ParameterSepadauereinzellastschriftbestandAbrufenV1));
fixed_field!(RowHiddes1ParameterSepadauereinzellastschriftEinrichten, ParameterSepadauereinzellastschriftEinrichtenV1, put group(ParameterSepadauereinzellastschriftEinrichtenV1));
fixed_field!(RowHiddls1ParameterSepadauereinzellastschriftLoeschen, ParameterSepadauereinzellastschriftLoeschenV1, put group(ParameterSepadauereinzellastschriftLoeschenV1));
fixed_field!(RowHiddns1ParameterSepadauereinzellastschriftAendern, ParameterSepadauereinzellastschriftAendernV1, put group(ParameterSepadauereinzellastschriftAendernV1));
fixed_field!(RowHiddus1ParameterSepadauereinzellastschriftAussetzen, ParameterSepadauereinzellastschriftAussetzenV1, put group(ParameterSepadauereinzellastschriftAussetzenV1));
fixed_field!(RowHidmcs1ParameterTerminierteSepacor1sammellastschrift, ParameterTerminierteSepacor1sammellastschriftV1, put group(ParameterTerminierteSepacor1sammellastschriftV1));
fixed_field!(RowHidmes1ParameterTerminierteSepasammellastschriftEinreichen, ParameterTerminierteSepasammellastschriftEinreichenV1, put group(ParameterTerminierteSepasammellastschriftEinreichenV1));
fixed_field!(RowHidmes2ParameterTerminierteSepasammellastschriftEinreichen, ParameterTerminierteSepasammellastschriftEinreichenV2, put group(ParameterTerminierteSepasammellastschriftEinreichenV2));
fixed_field!(RowHidsas1ParameterTerminierteSepaeinzellastschriftAendern, ParameterTerminierteSepaeinzellastschriftAendernV1, put group(ParameterTerminierteSepaeinzellastschriftAendernV1));
fixed_field!(RowHidsb1Buchungszeitpunkt, ZeitstempelV1, put group(ZeitstempelV1));
fixed_field!(RowHidsb1Betrag, PositiverBetragV1, put group(PositiverBetragV1));
fixed_field!(RowHidsb1NameZahlungsempfaenger, String, text scalar(an, an, 1, 70, &[]));
fixed_field!(RowHidsb1VerwendungszweckSepa, String, text scalar(an, an, 1, 140, &[]));
fixed_field!(RowHidscs1ParameterTerminierteSepacor1einzellastschrift, ParameterTerminierterSepacor1einzellastschriftV1, put group(ParameterTerminierterSepacor1einzellastschriftV1));
fixed_field!(RowHidses1ParameterTerminierteSepaeinzellastschriftEinreichen, ParameterTerminierteSepaeinzellastschriftEinreichenV1, put group(ParameterTerminierteSepaeinzellastschriftEinreichenV1));
fixed_field!(RowHidses2ParameterTerminierteSepaeinzellastschriftEinreichen, ParameterTerminierterSepaeinzellastschriftEinreichenV2, put group(ParameterTerminierterSepaeinzellastschriftEinreichenV2));
fixed_field!(RowHidsws1ParameterSepalastschriftwiderspruch, ParameterSepalastschriftwiderspruchV1, put group(ParameterSepalastschriftwiderspruchV1));
fixed_field!(RowHidvk2Fremdwaehrung, CurrencyCode, text scalar(parsed, an.as_str, 3, 3, &[]));
fixed_field!(RowHidvk2Standardeinheit, u64, text scalar(num, num, 1, 4, &["1", "100", "1000"]));
fixed_field!(RowHidvk2Kursnotierungsart, String, text scalar(an, an, 1, 1, &["1", "2"]));
fixed_field!(RowHidvk2Geldkurs, BoersenkursV1, put group(BoersenkursV1));
fixed_field!(RowHidvks2ParameterDevisenkurse, ParameterDevisenkurseV1, put group(ParameterDevisenkurseV1));
fixed_field!(RowHieca1Berichtszeitraum, BerichtszeitraumV2, put group(BerichtszeitraumV2));
fixed_field!(RowHieca1Kontoauszugsjahr, u64, text scalar(num, num, 4, 4, &[]));
fixed_field!(RowHieca1Kontoauszugsnummer, u64, text scalar(num, num, 1, 5, &[]));
fixed_field!(RowHieca1InformationenZumRechnungsabschluss, String, put scalar(txt, txt, 1, 65536, &[]));
fixed_field!(RowHieca1IbanKonto, Iban, text scalar(parsed_an, an.as_str, 1, 34, &[]));
fixed_field!(RowHieca1BicKonto, Bic, text scalar(parsed_an, an.as_str, 1, 11, &[]));
fixed_field!(RowHiecas1ParameterKontoauszugCamt, ParameterKontoauszugCamtV1, put group(ParameterKontoauszugCamtV1));
fixed_field!(RowHieka3Kontoauszugsformat, StatementFormat, text scalar(parsed, an.as_str, 1, 1, &["1", "2", "3"]));
fixed_field!(RowHiekas3ParameterKontoauszug, ParameterKontoauszugV2, put group(ParameterKontoauszugV2));
fixed_field!(RowHifda3Formatinformation, FormatinformationV2, put group(FormatinformationV2));
fixed_field!(RowHifdas3ParameterDokumentAnfordern, ParameterDokumentAnfordernV1, put group(ParameterDokumentAnfordernV1));
fixed_field!(RowHifdl3Dokumentgroesse, u64, text scalar(num, num, 1, 10, &[]));
fixed_field!(RowHifdl3Zusatzinformationen, String, put scalar(txt, txt, 1, 1024, &[]));
fixed_field!(RowHifdss3ParameterDokumentSenden, ParameterDokumentSendenV1, put group(ParameterDokumentSendenV1));
fixed_field!(RowHifga4Anlagekonto, NationalAccount, put group(NationalAccount));
fixed_field!(RowHifgb4Festgeldkondition, FestgeldkonditionV3, put group(FestgeldkonditionV3));
fixed_field!(RowHifgb4Wiederanlagekennzeichen, MaturityInstruction, text scalar(parsed, an.as_str, 1, 1, &["1", "2"]));
fixed_field!(RowHifgb4VersionDerKonditionen, VersionDerKonditionenV1, put group(VersionDerKonditionenV1));
fixed_field!(RowHifgb4Prolongation, ProlongationV2, put group(ProlongationV2));
fixed_field!(RowHifgks3ParameterFestgeldkonditionen, ParameterFestgeldkonditionenV1, put group(ParameterFestgeldkonditionenV1));
fixed_field!(RowHifgns4ParameterFestgeldneuanlage, ParameterFestgeldneuanlageV3, put group(ParameterFestgeldneuanlageV3));
fixed_field!(RowHifpb1ProduktnameRegistriert, String, text scalar(an, an, 1, 25, &[]));
fixed_field!(RowHifpb1Fintsproduktkategorie, String, text scalar(an, an, 1, 2, &["9"]));
fixed_field!(RowHifpb1Transaktionsinformationen, TransaktionsinformationenV1, put group(TransaktionsinformationenV1));
fixed_field!(RowHifpbs1ParameterRegistrierteFintskundenprodukteAnzeigen, ParameterRegistrierteFintskundenprodukteAnzeigenV1, put group(ParameterRegistrierteFintskundenprodukteAnzeigenV1));
fixed_field!(RowHifpos2ParameterFestpreisorder, ParameterFestpreisorderV2, put group(ParameterFestpreisorderV2));
fixed_field!(RowHifpos3ParameterFestpreisorder, ParameterFestpreisorderV3, put group(ParameterFestpreisorderV3));
fixed_field!(RowHifrds3ParameterFreistellungsdaten, ParameterFreistellungsdatenV1, put group(ParameterFreistellungsdatenV1));
fixed_field!(RowHifrds4ParameterFreistellungsdaten, ParameterFreistellungsdatenV2, put group(ParameterFreistellungsdatenV2));
fixed_field!(RowHigams4ParameterGastmeldung, ParameterGastmeldungV1, put group(ParameterGastmeldungV1));
fixed_field!(RowHiipe1Sepaccode, SepaCancellation, text scalar(parsed, an.as_str, 1, 1, &["3", "4"]));
fixed_field!(RowHiipes1ParameterTerminierteSepainstantPaymentSammelzahlung, ParameterTerminierteSepainstantPaymentSammelzahlungV1, put group(ParameterTerminierteSepainstantPaymentSammelzahlungV1));
fixed_field!(RowHiipes2ParameterTerminierteSepainstantPaymentSammelzahlung, ParameterTerminierteSepainstantPaymentSammelzahlungV2, put group(ParameterTerminierteSepainstantPaymentSammelzahlungV2));
fixed_field!(RowHiipms1ParameterSepainstantPaymentSammelzahlung, ParameterSepainstantPaymentSammelzahlungV1, put group(ParameterSepainstantPaymentSammelzahlungV1));
fixed_field!(RowHiipms2ParameterSepainstantPaymentSammelzahlung, ParameterSepainstantPaymentSammelzahlungV2, put group(ParameterSepainstantPaymentSammelzahlungV2));
fixed_field!(RowHiips1Sepaccode, SepaCancellation, text scalar(parsed, an.as_str, 1, 1, &["1", "2", "3", "4"]));
fixed_field!(RowHiips1StatusSepaauftrag, String, text scalar(an, an, 1, 1, &["1", "2", "3", "4", "5", "6", "7", "8", "9"]));
fixed_field!(RowHiipss1ParameterSepainstantPaymentStatus, ParameterSepainstantPaymentStatusV1, put group(ParameterSepainstantPaymentStatusV1));
fixed_field!(RowHiipzs1ParameterSepainstantPaymentZahlung, ParameterSepainstantPaymentZahlungV1, put group(ParameterSepainstantPaymentZahlungV1));
fixed_field!(RowHiipzs2ParameterSepainstantPaymentZahlung, ParameterSepainstantPaymentZahlungV2, put group(ParameterSepainstantPaymentZahlungV2));
fixed_field!(RowHiisss1ParameterSepainstantPaymentSammelzahlungStatus, ParameterSepainstantPaymentSammelzahlungStatusV1, put group(ParameterSepainstantPaymentSammelzahlungStatusV1));
fixed_field!(RowHikaa1Formattyp, String, text scalar(an, an, 1, 1, &["1", "2", "3", "4", "5", "6", "7", "9"]));
fixed_field!(RowHikaa2Konversation, KonversationV1, put group(KonversationV1));
fixed_field!(RowHikaas1ParameterPostfachnachrichtAbrufen, ParameterPostfachnachrichtAbrufenV1, put group(ParameterPostfachnachrichtAbrufenV1));
fixed_field!(RowHikaas2ParameterPostfachnachrichtAbrufen, ParameterPostfachnachrichtAbrufenV2, put group(ParameterPostfachnachrichtAbrufenV2));
fixed_field!(RowHikass2ParameterKartensperre, ParameterKartensperreV2, put group(ParameterKartensperreV2));
fixed_field!(RowHikau1Quittierung, ReceiptStatus, text scalar(parsed, an.as_str, 1, 1, &["0", "1", "2"]));
fixed_field!(RowHikau1UhrzeitDerErstellung, Time, text scalar(tim, tim, 6, 6, &[]));
fixed_field!(RowHikdms5ParameterKundenmeldung, ParameterKundenmeldungV1, put group(ParameterKundenmeldungV1));
fixed_field!(RowHineas2ParameterListeNeuemissionen, ParameterListeNeuemissionenV1, put group(ParameterListeNeuemissionenV1));
fixed_field!(RowHinezs2ParameterNeuemissionZeichnen, ParameterNeuemissionZeichnenV2, put group(ParameterNeuemissionZeichnenV2));
fixed_field!(RowHinezs3ParameterNeuemissionZeichnen, ParameterNeuemissionZeichnenV3, put group(ParameterNeuemissionZeichnenV3));
fixed_field!(RowHioan2Wertpapierorderstatus, String, text scalar(an, an, 1, 2, &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11"]));
fixed_field!(RowHipba1Postfachberechtigung, String, text scalar(an, an, 1, 1, &["I", "B", "G"]));
fixed_field!(RowHipkb1AnzahlTageOhneSca, u64, text scalar(bounded, bounded, 1, 2, &[], 0..=90));
fixed_field!(RowHipkb1AnzahlUnbedienterAbrufeProTag, u64, text scalar(bounded, bounded, 1, 1, &[], 0..=4));
fixed_field!(RowHipkb1MaximalerKleinbetrag, u64, text scalar(bounded, bounded, 1, 2, &[], 0..=30));
fixed_field!(RowHipkb1SummeKleinbetragszahlungenInFolge, u64, text scalar(bounded, bounded, 1, 3, &[], 0..=100));
fixed_field!(RowHipkb1AnzahlKleinbetragszahlungenInFolge, u64, text scalar(bounded, bounded, 1, 1, &[], 0..=5));
fixed_field!(RowHipkb1MaximalerBetragGemaessTra, u64, text scalar(bounded, bounded, 1, 3, &[], 0..=500));
fixed_field!(RowHipkb2StatusWhitelistZahlungsempfaengerkonten, String, text scalar(an, an, 1, 1, &["A", "I", "N"]));
fixed_field!(RowHipks1Sachgebietsbezeichnung, String, text scalar(an, an, 1, 20, &[]));
fixed_field!(RowHipofs1ParameterPostfachNachrichtenlisteAnfordern, ParameterPostfachnachrichtenlisteAnfordernV1, put group(ParameterPostfachnachrichtenlisteAnfordernV1));
fixed_field!(RowHipofs2ParameterPostfachNachrichtenlisteAnfordern, ParameterPostfachnachrichtenlisteAnfordernV2, put group(ParameterPostfachnachrichtenlisteAnfordernV2));
fixed_field!(RowHippbs1ParameterBestandDauerauftraegePrepaidkarteLaden, ParameterBestandDauerauftraegePrepaidkarteLadenV1, put group(ParameterBestandDauerauftraegePrepaidkarteLadenV1));
fixed_field!(RowHippds1ParameterPrepaidkarteLaden, ParameterPrepaidkarteLadenV1, put group(ParameterPrepaidkarteLadenV1));
fixed_field!(RowHippes1ParameterDauerauftragPrepaidkarteLadenEinrichten, ParameterDauerauftragPrepaidkarteLadenEinrichtenV1, put group(ParameterDauerauftragPrepaidkarteLadenEinrichtenV1));
fixed_field!(RowHipvb1Tpprolle, ThirdPartyRole, text scalar(parsed, an.as_str, 1, 2, &["1", "2", "3", "9"]));
fixed_field!(RowHipvb1Aispabonnement, AispabonnementV1, put group(AispabonnementV1));
fixed_field!(RowHipvbs1ParameterRegistrierteDrittdienstleisterAnzeigen, ParameterRegistrierteDrittdienstleisterAnzeigenV1, put group(ParameterRegistrierteDrittdienstleisterAnzeigenV1));
fixed_field!(RowHipvbs2ParameterRegistrierteDrittdienstleisterAnzeigen, ParameterRegistrierteDrittdienstleisterAnzeigenV2, put group(ParameterRegistrierteDrittdienstleisterAnzeigenV2));
fixed_field!(RowHipvls1ParameterEintragEinesRegistriertenDienstleistersWiderrufen, ParameterEintragEinesRegistriertenDrittdienstleistersWiderrufenV1, put group(ParameterEintragEinesRegistriertenDrittdienstleistersWiderrufenV1));
fixed_field!(RowHipwas1ParameterEintragInEinerPsd2WhitelistAendern, ParameterEintragInEinerPsd2WhitelistAendernV1, put group(ParameterEintragInEinerPsd2WhitelistAendernV1));
fixed_field!(RowHipwbs1ParameterEintraegeEinerWhitelistAbrufen, ParameterEintraegeEinerPsd2WhitelistAbrufenV1, put group(ParameterEintraegeEinerPsd2WhitelistAbrufenV1));
fixed_field!(RowHipwes1ParameterEintragInEinerPsd2WhitelistAnlegen, ParameterEintragInEinerPsd2WhitelistAnlegenV1, put group(ParameterEintragInEinerPsd2WhitelistAnlegenV1));
fixed_field!(RowHipwls1ParameterEintragAusEinerPsd2WhitelistLoeschen, ParameterEintragAusEinerPsd2WhitelistLoeschenV1, put group(ParameterEintragAusEinerPsd2WhitelistLoeschenV1));
fixed_field!(RowHisccs1ParameterSepaCardClearingNachrichtEinreichen, ParameterSepaCardClearingNachrichtEinreichenV1, put group(ParameterSepaCardClearingNachrichtEinreichenV1));
fixed_field!(RowHispas1ParameterSepakontoverbindungAnfordern, ParameterSepakontoverbindungAnfordernV1, put group(ParameterSepakontoverbindungAnfordernV1));
fixed_field!(RowHispas2ParameterSepakontoverbindungAnfordern, ParameterSepakontoverbindungAnfordernV2, put group(ParameterSepakontoverbindungAnfordernV2));
fixed_field!(RowHispas3ParameterSepakontoverbindungAnfordern, ParameterSepakontoverbindungAnfordernV3, put group(ParameterSepakontoverbindungAnfordernV3));
fixed_field!(RowHisrbs2ParameterSortenundReisescheckbestellung, ParameterSortenUndReisescheckbestellungV1, put group(ParameterSortenUndReisescheckbestellungV1));
fixed_field!(RowHisrks2ParameterSortenundReisescheckkonditionen, ParameterSortenUndReisescheckkonditionenV2, put group(ParameterSortenUndReisescheckkonditionenV2));
fixed_field!(RowHissrs1ParameterSepastatusreport, ParameterSepastatusreportV1, put group(ParameterSepastatusreportV1));
fixed_field!(RowHiszt1Zeitzone, String, text scalar(an, an, 1, 4, &[]));
fixed_field!(RowHiutas2ParameterUebersichtInstitutsverwalteterAuftraegeAnfordern, ParameterUebersichtInstitutsverwalteterAuftraegeAnfordernV2, put group(ParameterUebersichtInstitutsverwalteterAuftraegeAnfordernV2));
fixed_field!(RowHivdbs3ParameterVordruckbestellung, ParameterVordruckbestellungV1, put group(ParameterVordruckbestellungV1));
fixed_field!(RowHiwfos2ParameterFondsorder, ParameterFondsorderV2, put group(ParameterFondsorderV2));
fixed_field!(RowHiwfos3ParameterFondsorder, ParameterFondsorderV3, put group(ParameterFondsorderV3));
fixed_field!(RowHiwfp3Wertpapierreferenz, WertpapierreferenzV2, put group(WertpapierreferenzV2));
fixed_field!(RowHiwfp3Nominalzinssatz, Decimal, text scalar(parsed, wrt, 1, 15, &[]));
fixed_field!(RowHiwfp3Zinstermin, String, text scalar(dig, dig, 4, 4, &[]));
fixed_field!(RowHiwfp3EinheitDerEffektennotiz, String, text scalar(an, an, 1, 1, &["1", "2", "3", "4", "9"]));
fixed_field!(RowHiwfp3Kontingentinformation, String, text scalar(an, an, 1, 15, &[]));
fixed_field!(RowHiwfps3ParameterFestpreisangebote, ParameterFestpreisangeboteV3, put group(ParameterFestpreisangeboteV3));
fixed_field!(RowHiwoas3ParameterWertpapierorderaenderung, ParameterWertpapierorderaenderungV3, put group(ParameterWertpapierorderaenderungV3));
fixed_field!(RowHiwoas4ParameterWertpapierorderaenderung, ParameterWertpapierorderaenderungV4, put group(ParameterWertpapierorderaenderungV4));
fixed_field!(RowHiwpds6ParameterDepotaufstellung, ParameterDepotaufstellungV2, put group(ParameterDepotaufstellungV2));
fixed_field!(RowHiwphs3ParameterWichtigeInformationen, ParameterWichtigeInformationenV2, put group(ParameterWichtigeInformationenV2));
fixed_field!(RowHiwpk3Boersenplatz, String, text scalar(an, an, 4, 4, &[]));
fixed_field!(RowHiwpks3ParameterWertpapierkurse, ParameterWertpapierkurseV2, put group(ParameterWertpapierkurseV2));
fixed_field!(RowHiwpos3ParameterWertpapierorder, ParameterWertpapierorderV3, put group(ParameterWertpapierorderV3));
fixed_field!(RowHiwpos5ParameterWertpapierorder, ParameterWertpapierorderV4, put group(ParameterWertpapierorderV4));
fixed_field!(RowHiwprs3ParameterWertpapierreferenznummern, ParameterWertpapierreferenznummernV2, put group(ParameterWertpapierreferenznummernV2));
fixed_field!(RowHiwsds3ParameterWertpapierstammdaten, ParameterWertpapierstammdatenV1, put group(ParameterWertpapierstammdatenV1));
fixed_field!(RowHizdas1ParameterAendernAusfuehrungsdatumZahlungsverkehrsdatei, ParameterAendernAusfuehrungsdatumZahlungsverkehrsdateiV1, put group(ParameterAendernAusfuehrungsdatumZahlungsverkehrsdateiV1));
fixed_field!(RowHizdfs1ParameterZahlungsverkehrsdateiFreigeben, ParameterZahlungsverkehrsdateiFreigebenV1, put group(ParameterZahlungsverkehrsdateiFreigebenV1));
fixed_field!(RowHkadr1Adressdaten, AdressdatenV1, put group(AdressdatenV1));
fixed_field!(RowHkaom2Kostentraeger, String, text scalar(an, an, 1, 1, &["1", "2", "3"]));
fixed_field!(RowHkape1Kontoauszugsjahr, u64, text scalar(num, num, 1, 4, &[]));
fixed_field!(RowHkbaz1MaximaleAnzahlEintraege, u64, text scalar(bounded, bounded, 1, 4, &[], 1..=u64::MAX));
fixed_field!(RowHkbbs1UnterstuetzteSepaPainMessages, UnterstuetzteSepaPainMessagesV1, put group(UnterstuetzteSepaPainMessagesV1));
fixed_field!(RowHkbve1EntsperrenStatusAendern, String, text scalar(an, an, 1, 1, &[]));
fixed_field!(RowHkbvp1Epaymentpasswort, String, text scalar(an, an, 1, 48, &[]));
fixed_field!(RowHkbvr1Lieferadresse, LieferadresseV1, put group(LieferadresseV1));
fixed_field!(RowHkbvr1Telefonnummer, TelefonnummerV1, put group(TelefonnummerV1));
fixed_field!(RowHkbvr1Email, EmailV1, put group(EmailV1));
fixed_field!(RowHkbvr1BezeichnungDesTanmediums, String, text scalar(an, an, 1, 32, &[]));
fixed_field!(RowHkcan1UnterstuetzteCamtmessages, UnterstuetzteCamtmessagesV1, put group(UnterstuetzteCamtmessagesV1));
fixed_field!(RowHkdsw1Rueckgabegrund, DirectDebitReturnReason, text scalar(parsed, an.as_str, 4, 4, &["MD01", "MD06"]));
fixed_field!(RowHkeca1Kontoauszugsnummer, u64, text scalar(bounded, bounded, 1, 5, &[], 1..=u64::MAX));
fixed_field!(RowHkeca1Kontoauszugsjahr, u64, text scalar(bounded, bounded, 4, 4, &[], 1..=u64::MAX));
fixed_field!(RowHkfra1Kreditinstitutskennung, BankId, put group(BankId));
fixed_field!(RowHkfra1FamilienstandFreistellungsauftrag, String, text scalar(an, an, 1, 1, &["1", "2", "3", "4", "5", "6"]));
fixed_field!(RowHkgam4Adresse, AdresseV2, put group(AdresseV2));
fixed_field!(RowHkinf4Informationscodes, InformationscodesV1, put group(InformationscodesV1));
fixed_field!(RowHkiss1UnterstuetzePaymentStatusReports, UnterstuetzePaymentStatusReportsV1, put group(UnterstuetzePaymentStatusReportsV1));
fixed_field!(RowHknea2FilterNeuemissionen, FilterNeuemissionenV1, put group(FilterNeuemissionenV1));
fixed_field!(RowHkpcr2TppName, String, text scalar(an, an, 1, 64, &[]));
fixed_field!(RowHkpka2StatusWhitelistZahlungsempfaengerkonten, String, text scalar(an, an, 1, 1, &["A", "I"]));
fixed_field!(RowHkpof1Nachrichtentyp, String, text scalar(an, an, 1, 3, &[]));
fixed_field!(RowHkpvl2InformationAisp, InformationAispV1, put group(InformationAispV1));
fixed_field!(RowHkpvl2InformationPiisp, InformationPiispV1, put group(InformationPiispV1));
fixed_field!(RowHktmv3Informationscode, String, text scalar(an, an, 1, 10, &[]));
fixed_field!(RowHktmv3Thema, String, text scalar(an, an, 1, 200, &[]));
fixed_field!(RowHkvdb3GewuenschteAnzahl, u64, text scalar(bounded, bounded, 1, 3, &[], 1..=u64::MAX));
fixed_field!(RowHkwek1ErgebnisKundeninteraktion, CustomerDecision, text scalar(parsed, an.as_str, 1, 1, &["1", "2", "3"]));
fixed_field!(RowHkwpr3Region, String, text scalar(an, an, 1, 1, &["0", "1", "2"]));
fixed_field!(RowHkwpr3Wertpapiergruppen, WertpapiergruppenV1, put group(WertpapiergruppenV1));
fixed_field!(RowHkwsd5KennzeichenKaufVerkaufTausch, String, text scalar(an, an, 1, 1, &["K", "V"]));
fixed_field!(RowHkwso3Auftragsfilter, AuftragsfilterV3, put group(AuftragsfilterV3));
fixed_field!(RowHkwso5AuftragsfilterV4, AuftragsfilterV4, put group(AuftragsfilterV4));
fixed_field!(RowHkzda1Dateiinformation, DateiinformationV3, put group(DateiinformationV3));
record!(AdressdatenV1,
    adresstyp: String,
    strasse: Option<String>,
    hausnummer: Option<String>,
    postfach: Option<String>,
    plz: String,
    ort: String,
    auslaendischer_postcode: Option<String>,
    laenderkennzeichen: Option<CountryCode>,
    telefonnummer_dienstlich: Option<String>,
    telefonnummer_privat: Option<String>,
    telefaxnummer: Option<String>,
    emailadresse: Option<String>,
);
value_record!(AdressdatenV1, Group,
    adresstyp: required(1) put scalar(an, an, 1, 1, &["1", "2", "3"]);
    strasse: optional(1) put scalar(an, an, 1, 35, &[]);
    hausnummer: optional(1) put scalar(an, an, 1, 10, &[]);
    postfach: optional(1) put scalar(an, an, 1, 10, &[]);
    plz: required(1) put scalar(an, an, 1, 10, &[]);
    ort: required(1) put scalar(an, an, 1, 35, &[]);
    auslaendischer_postcode: optional(1) put scalar(an, an, 1, 2, &[]);
    laenderkennzeichen: optional(1) put scalar(parsed, an.as_str, 3, 3, &[]);
    telefonnummer_dienstlich: optional(1) put scalar(an, an, 1, 35, &[]);
    telefonnummer_privat: optional(1) put scalar(an, an, 1, 35, &[]);
    telefaxnummer: optional(1) put scalar(an, an, 1, 35, &[]);
    emailadresse: optional(1) put scalar(an, an, 1, 35, &[]);
);
value_serde!(AdressdatenV1, Group, group);
record!(AdresseV2,
    name_1: String,
    name_2: Option<String>,
    strasse_postfach: String,
    plz: String,
    ort: String,
    land: Option<CountryCode>,
    telefon: Option<String>,
    telefaxnummer: Option<String>,
    emailadresse: Option<String>,
);
value_record!(AdresseV2, Group,
    name_1: required(1) put scalar(an, an, 1, 35, &[]);
    name_2: optional(1) put scalar(an, an, 1, 35, &[]);
    strasse_postfach: required(1) put scalar(an, an, 1, 35, &[]);
    plz: required(1) put scalar(an, an, 1, 10, &[]);
    ort: required(1) put scalar(an, an, 1, 35, &[]);
    land: optional(1) put scalar(parsed, an.as_str, 3, 3, &[]);
    telefon: optional(1) put scalar(an, an, 1, 35, &[]);
    telefaxnummer: optional(1) put scalar(an, an, 1, 35, &[]);
    emailadresse: optional(1) put scalar(an, an, 1, 35, &[]);
);
value_serde!(AdresseV2, Group, group);
record!(AispabonnementV1,
    aispabrufe_taeglich: Option<u64>,
    aispabodauer: Option<u64>,
    aisphistorie: Option<u64>,
);
value_record!(AispabonnementV1, Group,
    aispabrufe_taeglich: optional(1) put scalar(bounded, bounded, 1, 2, &[], 0..=4);
    aispabodauer: optional(1) put scalar(bounded, bounded, 1, 3, &[], 0..=90);
    aisphistorie: optional(1) put scalar(bounded, bounded, 1, 3, &[], 0..=90);
);
value_serde!(AispabonnementV1, Group, group);
value_record!(Amount, Group,
    value: required(1) put scalar(parsed, wrt, 1, 15, &[]);
    currency: required(1) put scalar(parsed, an.as_str, 3, 3, &[]);
);
record!(AngabenZuEmpfaengerkontenV1,
    kontoverbindung_international_empfaenger: KontoverbindungInternationalV1,
    name_1_empfaenger: Option<String>,
    name_2_empfaenger: Option<String>,
    kontoart: Option<u64>,
    kontoproduktbezeichnung: Option<String>,
);
value_record!(AngabenZuEmpfaengerkontenV1, Group,
    kontoverbindung_international_empfaenger: required(6) nested group(KontoverbindungInternationalV1);
    name_1_empfaenger: optional(1) put scalar(an, an, 1, 35, &[]);
    name_2_empfaenger: optional(1) put scalar(an, an, 1, 35, &[]);
    kontoart: optional(1) put scalar(num, num, 1, 2, &[]);
    kontoproduktbezeichnung: optional(1) put scalar(an, an, 1, 30, &[]);
);
value_serde!(AngabenZuEmpfaengerkontenV1, Group, group);
record!(AuftragsfilterV3,
    status: Vec<String>,
);
value_record!(AuftragsfilterV3, Group,
    status: list(1, 1, 9) put scalar(an, an, 1, 2, &["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11"]);
);
value_serde!(AuftragsfilterV3, Group, group);
record!(AuftragsfilterV4,
    wertpapierorderstatus: Vec<String>,
);
value_record!(AuftragsfilterV4, Group,
    wertpapierorderstatus: list(1, 1, 9) put scalar(an, an, 1, 2, &["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17"]);
);
value_serde!(AuftragsfilterV4, Group, group);
record!(AussetzungV3,
    aussetzung_jaehrlich_wiederkehrend: bool,
    aussetzen_von: Option<Date>,
    aussetzen_bis: Option<Date>,
    anzahl_aussetzungen: Option<u64>,
    abweichender_betrag: Option<Amount>,
);
value_record!(AussetzungV3, Group,
    aussetzung_jaehrlich_wiederkehrend: required(1) put scalar(jn, jn, 1, 1, &[]);
    aussetzen_von: optional(1) put scalar(dat, dat, 8, 8, &[]);
    aussetzen_bis: optional(1) put scalar(dat, dat, 8, 8, &[]);
    anzahl_aussetzungen: optional(1) put scalar(num, num, 1, 2, &[]);
    abweichender_betrag: optional(2) nested group(Amount);
);
value_serde!(AussetzungV3, Group, group);
record!(AuswahllisteMoeglicherEpaymentreferenzkontenV1,
    moegliches_epaymentreferenzkonto: Vec<MoeglichesEpaymentreferenzkontoV1>,
);
value_record!(AuswahllisteMoeglicherEpaymentreferenzkontenV1, Group,
    moegliches_epaymentreferenzkonto: list(10, 1, usize::MAX) nested group(MoeglichesEpaymentreferenzkontoV1);
);
value_serde!(AuswahllisteMoeglicherEpaymentreferenzkontenV1, Group, group);
value_record!(BankId, Group,
    country: required(1) put scalar(parsed, an.as_str, 3, 3, &[]);
    code: optional(1) put scalar(an, an, 1, 30, &[]);
);
record!(BerichtszeitraumV2,
    startdatum: Date,
    endedatum: Option<Date>,
);
value_record!(BerichtszeitraumV2, Group,
    startdatum: required(1) put scalar(dat, dat, 8, 8, &[]);
    endedatum: optional(1) put scalar(dat, dat, 8, 8, &[]);
);
value_serde!(BerichtszeitraumV2, Group, group);
record!(BestellkonditionenV2,
    konditionenversion: String,
    konditionenart: String,
    auslieferungsart: String,
    kommission: Option<Decimal>,
    mindestkommissionsbetrag: Option<Amount>,
    bearbeitungspreis: Option<Amount>,
    versandkostenanteil: Option<Amount>,
);
value_record!(BestellkonditionenV2, Group,
    konditionenversion: required(1) put scalar(an, an, 1, 10, &[]);
    konditionenart: required(1) put scalar(an, an, 1, 1, &["1", "2", "3"]);
    auslieferungsart: required(1) put scalar(an, an, 1, 1, &["1", "2", "3", "4"]);
    kommission: optional(1) put scalar(parsed, wrt, 1, 15, &[]);
    mindestkommissionsbetrag: optional(2) nested group(Amount);
    bearbeitungspreis: optional(2) nested group(Amount);
    versandkostenanteil: optional(2) nested group(Amount);
);
value_serde!(BestellkonditionenV2, Group, group);
record!(BestellungV2,
    gesamtbestellbetrag: Amount,
    stueckelungsmoeglichkeit: Option<String>,
    stuecknennwert: Option<Decimal>,
);
value_record!(BestellungV2, Group,
    gesamtbestellbetrag: required(2) nested group(Amount);
    stueckelungsmoeglichkeit: optional(1) put scalar(an, an, 1, 1, &["1", "2", "3"]);
    stuecknennwert: optional(1) put scalar(parsed, wrt, 1, 15, &[]);
);
value_serde!(BestellungV2, Group, group);
record!(BoersenkursV1,
    kurs: Decimal,
    waehrung_der_kursnotierung: Option<CurrencyCode>,
    kurszusatz: Option<String>,
    datum: Date,
    uhrzeit: Option<Time>,
    boersenplatz: Option<String>,
);
value_record!(BoersenkursV1, Group,
    kurs: required(1) put scalar(parsed, wrt, 1, 15, &[]);
    waehrung_der_kursnotierung: optional(1) put scalar(parsed, an.as_str, 3, 3, &[]);
    kurszusatz: optional(1) put scalar(an, an, 1, 5, &[]);
    datum: required(1) put scalar(dat, dat, 8, 8, &[]);
    uhrzeit: optional(1) put scalar(tim, tim, 6, 6, &[]);
    boersenplatz: optional(1) put scalar(an, an, 4, 4, &[]);
);
value_serde!(BoersenkursV1, Group, group);
record!(BoersenplatzinformationV3,
    boersenplatz: String,
    handelswaehrung: CurrencyCode,
    handelstyp: Option<String>,
    handelstyp_xetra: Option<String>,
    kleinste_handelbare_einheit: Option<Decimal>,
    marktsegment_ausland: Option<String>,
    marktsegment_inland: Vec<String>,
);
value_record!(BoersenplatzinformationV3, Group,
    boersenplatz: required(1) put scalar(an, an, 4, 4, &[]);
    handelswaehrung: required(1) put scalar(parsed, an.as_str, 3, 3, &[]);
    handelstyp: optional(1) put scalar(an, an, 1, 2, &[]);
    handelstyp_xetra: optional(1) put scalar(an, an, 1, 2, &["10", "20", "30", "40", "50", "60", "70"]);
    kleinste_handelbare_einheit: optional(1) put scalar(parsed, wrt, 1, 15, &[]);
    marktsegment_ausland: optional(1) put scalar(an, an, 1, 80, &[]);
    marktsegment_inland: list(1, 0, 9) put scalar(an, an, 1, 1, &["1", "2", "3", "4", "5", "6", "7", "9", "D", "E", "F", "G", "H", "I", "N", "O"]);
);
value_serde!(BoersenplatzinformationV3, Group, group);
record!(DateiinformationV3,
    kennzeichen_dateiformat: String,
    betragssumme: Amount,
    kennzeichen_gutschrift_lastschrift: String,
    anzahl_zahlungssaetze: Option<u64>,
    ausfuehrungsdatum: Option<Date>,
    einreichername: Option<String>,
    erstellungsdatum_datei: Option<ZeitstempelV1>,
    dateiid: Option<String>,
    hashwert: Option<Vec<u8>>,
    ausfuehrungsdatum_neu: Option<Date>,
    zusatzinformationen: Option<String>,
);
value_record!(DateiinformationV3, Group,
    kennzeichen_dateiformat: required(1) put scalar(an, an, 1, 1, &["0", "1", "2"]);
    betragssumme: required(2) nested group(Amount);
    kennzeichen_gutschrift_lastschrift: required(1) put scalar(an, an, 1, 1, &["G", "L"]);
    anzahl_zahlungssaetze: optional(1) put scalar(num, num, 1, 7, &[]);
    ausfuehrungsdatum: optional(1) put scalar(dat, dat, 8, 8, &[]);
    einreichername: optional(1) put scalar(an, an, 1, 35, &[]);
    erstellungsdatum_datei: optional(2) nested group(ZeitstempelV1);
    dateiid: optional(1) put scalar(txt, txt, 1, 35, &[]);
    hashwert: optional(1) put scalar(bin, bin, 0, 512, &[]);
    ausfuehrungsdatum_neu: optional(1) put scalar(dat, dat, 8, 8, &[]);
    zusatzinformationen: optional(1) put scalar(an, an, 1, 200, &[]);
);
value_serde!(DateiinformationV3, Group, group);
record!(DatensatzZielmarktV1,
    bezeichnung_kriterium: String,
    produktkriteriumsauspraegung: Option<String>,
    negative_produktkriteriumsauspraegung: Option<String>,
);
value_record!(DatensatzZielmarktV1, Group,
    bezeichnung_kriterium: required(1) put scalar(an, an, 1, 50, &[]);
    produktkriteriumsauspraegung: optional(1) put scalar(an, an, 1, 200, &[]);
    negative_produktkriteriumsauspraegung: optional(1) put scalar(an, an, 1, 200, &[]);
);
value_serde!(DatensatzZielmarktV1, Group, group);
record!(DauerauftragdetailsV3,
    erstmals_ausfuehren_am: VirtualDate,
    zeiteinheit: ScheduleUnit,
    turnus: u64,
    ausfuehrungstag: u64,
    letztmals_ausfuehren_am: Option<VirtualDate>,
);
value_record!(DauerauftragdetailsV3, Group,
    erstmals_ausfuehren_am: required(1) put scalar(vdat, vdat, 8, 8, &[]);
    zeiteinheit: required(1) put scalar(parsed, an.as_str, 1, 1, &["M", "W"]);
    turnus: required(1) put scalar(bounded, bounded, 1, 2, &[], 1..=u64::MAX);
    ausfuehrungstag: required(1) put scalar(bounded, bounded, 1, 2, &[], 1..=u64::MAX);
    letztmals_ausfuehren_am: optional(1) put scalar(vdat, vdat, 8, 8, &[]);
);
value_serde!(DauerauftragdetailsV3, Group, group);
record!(EmailV1,
    art_der_erreichbarkeit: Option<String>,
    emailadresse: String,
);
value_record!(EmailV1, Group,
    art_der_erreichbarkeit: optional(1) put scalar(an, an, 1, 1, &["1", "2", "9"]);
    emailadresse: required(1) put scalar(an, an, 1, 256, &[]);
);
value_serde!(EmailV1, Group, group);
record!(EpaymentanbietermerkmaleV1,
    epaymentanbieter: u64,
    name_epaymentanbieter: String,
    minimale_laenge_passwort: u64,
    maximale_laenge_passwort: u64,
    passwortregeln_vorhanden: Option<bool>,
    erlaubte_zeichen_benutzername: Option<String>,
    erlaubte_zeichen_passwort: Option<String>,
);
value_record!(EpaymentanbietermerkmaleV1, Group,
    epaymentanbieter: required(1) put scalar(num, num, 1, 2, &[]);
    name_epaymentanbieter: required(1) put scalar(an, an, 1, 35, &[]);
    minimale_laenge_passwort: required(1) put scalar(num, num, 1, 2, &[]);
    maximale_laenge_passwort: required(1) put scalar(num, num, 1, 2, &[]);
    passwortregeln_vorhanden: optional(1) put scalar(jn, jn, 1, 1, &[]);
    erlaubte_zeichen_benutzername: optional(1) put scalar(an, an, 1, 99, &[]);
    erlaubte_zeichen_passwort: optional(1) put scalar(an, an, 1, 99, &[]);
);
value_serde!(EpaymentanbietermerkmaleV1, Group, group);
record!(FestgeldkonditionV3,
    anlagedatum: Date,
    ablaufdatum: Date,
    zinssatz: Decimal,
    zinsmethode: String,
    anlagebetrag_von: Option<Amount>,
    anlagebetrag_bis: Option<Amount>,
    konditionenidentifikation: Option<String>,
    konditionenbezeichnung: Option<String>,
);
value_record!(FestgeldkonditionV3, Group,
    anlagedatum: required(1) put scalar(dat, dat, 8, 8, &[]);
    ablaufdatum: required(1) put scalar(dat, dat, 8, 8, &[]);
    zinssatz: required(1) put scalar(parsed, wrt, 1, 15, &[]);
    zinsmethode: required(1) put scalar(an, an, 1, 1, &["A", "B", "C", "D", "E", "F", "Z"]);
    anlagebetrag_von: optional(2) nested group(Amount);
    anlagebetrag_bis: optional(2) nested group(Amount);
    konditionenidentifikation: optional(1) put scalar(an, an, 1, 30, &[]);
    konditionenbezeichnung: optional(1) put scalar(an, an, 1, 30, &[]);
);
value_serde!(FestgeldkonditionV3, Group, group);
record!(FilterNeuemissionenV1,
    emissionsstatus: Vec<String>,
);
value_record!(FilterNeuemissionenV1, Group,
    emissionsstatus: list(1, 1, 4) put scalar(an, an, 1, 1, &["1", "2", "3", "4"]);
);
value_serde!(FilterNeuemissionenV1, Group, group);
record!(FormatinformationV2,
    formattyp: String,
    formatbezeichnung: String,
    formatversion: String,
);
value_record!(FormatinformationV2, Group,
    formattyp: required(1) put scalar(an, an, 1, 1, &["1", "9"]);
    formatbezeichnung: required(1) put scalar(an, an, 1, 10, &[]);
    formatversion: required(1) put scalar(an, an, 1, 10, &[]);
);
value_serde!(FormatinformationV2, Group, group);
record!(FormatinformationV3,
    formattyp: String,
    formatbezeichnung: String,
    formatversion: String,
);
value_record!(FormatinformationV3, Group,
    formattyp: required(1) put scalar(an, an, 1, 1, &["1", "2", "3", "4", "5", "6", "7", "9"]);
    formatbezeichnung: required(1) put scalar(an, an, 1, 10, &[]);
    formatversion: required(1) put scalar(an, an, 1, 10, &[]);
);
value_serde!(FormatinformationV3, Group, group);
record!(FormularV1,
    formularcode: u64,
    formularbezeichnung: String,
    adressaufdruck_moeglich: bool,
);
value_record!(FormularV1, Group,
    formularcode: required(1) put scalar(num, num, 1, 2, &[]);
    formularbezeichnung: required(1) put scalar(an, an, 1, 35, &[]);
    adressaufdruck_moeglich: required(1) put scalar(jn, jn, 1, 1, &[]);
);
value_serde!(FormularV1, Group, group);
record!(FreitextinformationenV1,
    informationscode: String,
    freitextmeldung: String,
);
value_record!(FreitextinformationenV1, Group,
    informationscode: required(1) put scalar(an, an, 1, 10, &[]);
    freitextmeldung: required(1) put scalar(txt, txt, 1, 2048, &[]);
);
value_serde!(FreitextinformationenV1, Group, group);
record!(InformationAispV1,
    aktives_aispabonnement: bool,
    aispabonnementkennung: Option<String>,
    aispabrufe_taeglich: Option<u64>,
    aispabodauer: Option<u64>,
    aisphistorie: Option<u64>,
    anzahl_transaktionen_gesamt: Option<u64>,
    datum_letzte_transaktion: Option<Date>,
    uhrzeit_letzte_transaktion: Option<Time>,
    alle_konten: Option<bool>,
    kontoverbindung_international: Vec<KontoverbindungInternationalV1>,
);
value_record!(InformationAispV1, Group,
    aktives_aispabonnement: required(1) put scalar(jn, jn, 1, 1, &[]);
    aispabonnementkennung: optional(1) put scalar(an, an, 1, 64, &[]);
    aispabrufe_taeglich: optional(1) put scalar(bounded, bounded, 1, 2, &[], 0..=4);
    aispabodauer: optional(1) put scalar(bounded, bounded, 1, 3, &[], 0..=90);
    aisphistorie: optional(1) put scalar(bounded, bounded, 1, 3, &[], 0..=90);
    anzahl_transaktionen_gesamt: optional(1) put scalar(num, num, 1, 16, &[]);
    datum_letzte_transaktion: optional(1) put scalar(dat, dat, 8, 8, &[]);
    uhrzeit_letzte_transaktion: optional(1) put scalar(tim, tim, 6, 6, &[]);
    alle_konten: optional(1) put scalar(jn, jn, 1, 1, &[]);
    kontoverbindung_international: list(6, 0, usize::MAX) nested group(KontoverbindungInternationalV1);
);
value_serde!(InformationAispV1, Group, group);
record!(InformationPiispV1,
    kontoverbindung_international: KontoverbindungInternationalV1,
    piispkartennummer: Option<String>,
    piispkartenproduktbezeichnung: Option<String>,
    anzahl_transaktionen_gesamt: Option<u64>,
    datum_letzte_transaktion: Option<Date>,
    uhrzeit_letzte_transaktion: Option<Time>,
);
value_record!(InformationPiispV1, Group,
    kontoverbindung_international: required(6) nested group(KontoverbindungInternationalV1);
    piispkartennummer: optional(1) put scalar(an, an, 1, 99, &[]);
    piispkartenproduktbezeichnung: optional(1) put scalar(an, an, 1, 35, &[]);
    anzahl_transaktionen_gesamt: optional(1) put scalar(num, num, 1, 16, &[]);
    datum_letzte_transaktion: optional(1) put scalar(dat, dat, 8, 8, &[]);
    uhrzeit_letzte_transaktion: optional(1) put scalar(tim, tim, 6, 6, &[]);
);
value_serde!(InformationPiispV1, Group, group);
record!(InformationPispV1,
    kontoverbindung_international: KontoverbindungInternationalV1,
    anzahl_transaktionen_gesamt: Option<u64>,
    datum_letzte_transaktion: Option<Date>,
    uhrzeit_letzte_transaktion: Option<Time>,
);
value_record!(InformationPispV1, Group,
    kontoverbindung_international: required(6) nested group(KontoverbindungInternationalV1);
    anzahl_transaktionen_gesamt: optional(1) put scalar(num, num, 1, 16, &[]);
    datum_letzte_transaktion: optional(1) put scalar(dat, dat, 8, 8, &[]);
    uhrzeit_letzte_transaktion: optional(1) put scalar(tim, tim, 6, 6, &[]);
);
value_serde!(InformationPispV1, Group, group);
record!(InformationenPiispV1,
    information_piisp: Vec<InformationPiispV1>,
);
value_record!(InformationenPiispV1, Group,
    information_piisp: list(11, 1, usize::MAX) nested group(InformationPiispV1);
);
value_serde!(InformationenPiispV1, Group, group);
record!(InformationenPispV1,
    information_pisp: Vec<InformationPispV1>,
);
value_record!(InformationenPispV1, Group,
    information_pisp: list(9, 1, usize::MAX) nested group(InformationPispV1);
);
value_serde!(InformationenPispV1, Group, group);
record!(InformationenV3,
    informationscode: String,
    beschreibung: String,
    informationsart: String,
    version_der_information: Option<Date>,
    format_der_information: Option<String>,
    erlaeuterungen: Vec<String>,
);
value_record!(InformationenV3, Group,
    informationscode: required(1) put scalar(an, an, 1, 10, &[]);
    beschreibung: required(1) put scalar(an, an, 1, 35, &[]);
    informationsart: required(1) put scalar(an, an, 1, 1, &["F", "S", "T"]);
    version_der_information: optional(1) put scalar(dat, dat, 8, 8, &[]);
    format_der_information: optional(1) put scalar(an, an, 1, 3, &[]);
    erlaeuterungen: list(1, 0, 5) put scalar(an, an, 1, 35, &[]);
);
value_serde!(InformationenV3, Group, group);
record!(InformationenZurReferenzV1,
    referenz: String,
    sepaccode: Option<SepaCancellation>,
    status_sepaauftrag: Option<String>,
);
value_record!(InformationenZurReferenzV1, Group,
    referenz: required(1) put scalar(an, an, 1, 99, &[]);
    sepaccode: optional(1) put scalar(parsed, an.as_str, 1, 1, &["1", "2", "3"]);
    status_sepaauftrag: optional(1) put scalar(an, an, 1, 1, &["1", "2", "3", "4", "5"]);
);
value_serde!(InformationenZurReferenzV1, Group, group);
record!(InformationscodesV1,
    informationscode: Vec<String>,
);
value_record!(InformationscodesV1, Group,
    informationscode: list(1, 1, 9) put scalar(an, an, 1, 10, &[]);
);
value_serde!(InformationscodesV1, Group, group);
record!(InstitutsmerkmaleV1,
    institutskennzeichen: u64,
    institutsname: String,
);
value_record!(InstitutsmerkmaleV1, Group,
    institutskennzeichen: required(1) put scalar(num, num, 1, 2, &[]);
    institutsname: required(1) put scalar(an, an, 1, 100, &[]);
);
value_serde!(InstitutsmerkmaleV1, Group, group);
record!(KontoverbindungInternationalV1,
    iban: Option<Iban>,
    bic: Option<Bic>,
    konto_depotnummer: Option<String>,
    unterkontomerkmal: Option<String>,
    kreditinstitutskennung: Option<BankId>,
);
value_record!(KontoverbindungInternationalV1, Group,
    iban: optional(1) put scalar(parsed_an, an.as_str, 1, 34, &[]);
    bic: optional(1) put scalar(parsed_an, an.as_str, 1, 11, &[]);
    konto_depotnummer: optional(1) put scalar(an, an, 1, 30, &[]);
    unterkontomerkmal: optional(1) put scalar(an, an, 1, 30, &[]);
    kreditinstitutskennung: optional(2) nested group(BankId);
);
value_serde!(KontoverbindungInternationalV1, Group, group);
record!(KontoverbindungZvInternationalV1,
    kontoverwendung_sepa: bool,
    iban: Option<Iban>,
    bic: Option<Bic>,
    konto_depotnummer: String,
    unterkontomerkmal: Option<String>,
    kreditinstitutskennung: BankId,
);
value_record!(KontoverbindungZvInternationalV1, Group,
    kontoverwendung_sepa: required(1) put scalar(jn, jn, 1, 1, &[]);
    iban: optional(1) put scalar(parsed_an, an.as_str, 1, 34, &[]);
    bic: optional(1) put scalar(parsed_an, an.as_str, 1, 11, &[]);
    konto_depotnummer: required(1) put scalar(an, an, 1, 30, &[]);
    unterkontomerkmal: optional(1) put scalar(an, an, 1, 30, &[]);
    kreditinstitutskennung: required(2) nested group(BankId);
);
value_serde!(KontoverbindungZvInternationalV1, Group, group);
record!(KonversationV1,
    kundenberater: Option<String>,
    telefon: Option<String>,
    telefaxnummer: Option<String>,
    emailadresse: Option<String>,
    konversationsantwort: Option<String>,
    konversationstext: Option<String>,
    dateiname: Option<String>,
);
value_record!(KonversationV1, Group,
    kundenberater: optional(1) put scalar(an, an, 1, 35, &[]);
    telefon: optional(1) put scalar(an, an, 1, 35, &[]);
    telefaxnummer: optional(1) put scalar(an, an, 1, 35, &[]);
    emailadresse: optional(1) put scalar(an, an, 1, 35, &[]);
    konversationsantwort: optional(1) put scalar(an, an, 1, usize::MAX, &[]);
    konversationstext: optional(1) put scalar(an, an, 1, usize::MAX, &[]);
    dateiname: optional(1) put scalar(an, an, 1, 256, &[]);
);
value_serde!(KonversationV1, Group, group);
record!(LieferadresseV1,
    adresstyp: Option<String>,
    vorname_fuer_lieferadresse: Option<String>,
    nachname_fuer_lieferadresse: Option<String>,
    adresszusatz: Option<String>,
    strasse: Option<String>,
    hausnummer: Option<String>,
    postfach: Option<String>,
    plz: String,
    ort: String,
    auslaendischer_postcode: Option<String>,
    laenderkennzeichen: Option<CountryCode>,
);
value_record!(LieferadresseV1, Group,
    adresstyp: optional(1) put scalar(an, an, 1, 1, &["1", "2", "3"]);
    vorname_fuer_lieferadresse: optional(1) put scalar(an, an, 1, 100, &[]);
    nachname_fuer_lieferadresse: optional(1) put scalar(an, an, 1, 100, &[]);
    adresszusatz: optional(1) put scalar(an, an, 1, 100, &[]);
    strasse: optional(1) put scalar(an, an, 1, 35, &[]);
    hausnummer: optional(1) put scalar(an, an, 1, 10, &[]);
    postfach: optional(1) put scalar(an, an, 1, 10, &[]);
    plz: required(1) put scalar(an, an, 1, 10, &[]);
    ort: required(1) put scalar(an, an, 1, 35, &[]);
    auslaendischer_postcode: optional(1) put scalar(an, an, 1, 2, &[]);
    laenderkennzeichen: optional(1) put scalar(parsed, an.as_str, 3, 3, &[]);
);
value_serde!(LieferadresseV1, Group, group);
record!(ListeEmailadressenV1,
    email: Vec<EmailV1>,
);
value_record!(ListeEmailadressenV1, Group,
    email: list(2, 1, usize::MAX) nested group(EmailV1);
);
value_serde!(ListeEmailadressenV1, Group, group);
record!(ListeEpaymentreferenzkontenV1,
    epaymentreferenzkonto: Vec<KontoverbindungInternationalV1>,
);
value_record!(ListeEpaymentreferenzkontenV1, Group,
    epaymentreferenzkonto: list(6, 1, usize::MAX) nested group(KontoverbindungInternationalV1);
);
value_serde!(ListeEpaymentreferenzkontenV1, Group, group);
record!(ListeTelefonnummernV1,
    telefonnummer: Vec<TelefonnummerV1>,
);
value_record!(ListeTelefonnummernV1, Group,
    telefonnummer: list(3, 1, usize::MAX) nested group(TelefonnummerV1);
);
value_serde!(ListeTelefonnummernV1, Group, group);
record!(MoeglichesEpaymentreferenzkontoV1,
    iban: Option<Iban>,
    bic: Option<Bic>,
    konto_depotnummer: Option<String>,
    unterkontomerkmal: Option<String>,
    laenderkennzeichen: Option<CountryCode>,
    kreditinstitutscode: Option<String>,
    name_1: Option<String>,
    name_2: Option<String>,
    kontoart: Option<u64>,
    kontoproduktbezeichnung: Option<String>,
);
value_record!(MoeglichesEpaymentreferenzkontoV1, Group,
    iban: optional(1) put scalar(parsed_an, an.as_str, 1, 34, &[]);
    bic: optional(1) put scalar(parsed_an, an.as_str, 1, 11, &[]);
    konto_depotnummer: optional(1) put scalar(an, an, 1, 30, &[]);
    unterkontomerkmal: optional(1) put scalar(an, an, 1, 30, &[]);
    laenderkennzeichen: optional(1) put scalar(parsed, an.as_str, 3, 3, &[]);
    kreditinstitutscode: optional(1) put scalar(an, an, 1, 30, &[]);
    name_1: optional(1) put scalar(an, an, 1, 35, &[]);
    name_2: optional(1) put scalar(an, an, 1, 35, &[]);
    kontoart: optional(1) put scalar(num, num, 1, 2, &[]);
    kontoproduktbezeichnung: optional(1) put scalar(an, an, 1, 30, &[]);
);
value_serde!(MoeglichesEpaymentreferenzkontoV1, Group, group);
record!(NachrichtentypinformationV1,
    nachrichtentyp: String,
    nachrichtentypbezeichnung: String,
);
value_record!(NachrichtentypinformationV1, Group,
    nachrichtentyp: required(1) put scalar(an, an, 1, 3, &[]);
    nachrichtentypbezeichnung: required(1) put scalar(an, an, 1, 60, &[]);
);
value_serde!(NachrichtentypinformationV1, Group, group);
value_record!(NationalAccount, Group,
    number: required(1) put scalar(an, an, 1, 30, &[]);
    subaccount: optional(1) put scalar(an, an, 1, 30, &[]);
    bank: required(2) nested group(BankId);
);
record!(NennwerteV1,
    stuecknennwert: Vec<Decimal>,
);
value_record!(NennwerteV1, Group,
    stuecknennwert: list(1, 1, 10) put scalar(parsed, wrt, 1, 15, &[]);
);
value_serde!(NennwerteV1, Group, group);
record!(ParameterAbfrageEpaymentstatusV1,
    epayment_anbietermerkmale: Vec<EpaymentanbietermerkmaleV1>,
);
value_record!(ParameterAbfrageEpaymentstatusV1, Group,
    epayment_anbietermerkmale: list(7, 1, 99) nested group(EpaymentanbietermerkmaleV1);
);
value_serde!(ParameterAbfrageEpaymentstatusV1, Group, group);
record!(ParameterAendernAusfuehrungsdatumZahlungsverkehrsdateiV1,
    maximale_vorlaufzeit: u64,
);
value_record!(ParameterAendernAusfuehrungsdatumZahlungsverkehrsdateiV1, Group,
    maximale_vorlaufzeit: required(1) put scalar(num, num, 1, 4, &[]);
);
value_serde!(
    ParameterAendernAusfuehrungsdatumZahlungsverkehrsdateiV1,
    Group,
    group
);
record!(ParameterAuftragsdetailsFuerCtransaktionenV1,
    eingabe_anzahl_eintraege_erlaubt: bool,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterAuftragsdetailsFuerCtransaktionenV1, Group,
    eingabe_anzahl_eintraege_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 9) put scalar(an, an, 1, 256, &[]);
);
value_serde!(ParameterAuftragsdetailsFuerCtransaktionenV1, Group, group);
record!(ParameterAuslandsueberweisungOhneMeldeteilV2,
    ibanangabe_moeglich: bool,
    laenderinformation_auslandsueberweisung_ohne_meldeteil: Vec<String>,
);
value_record!(ParameterAuslandsueberweisungOhneMeldeteilV2, Group,
    ibanangabe_moeglich: required(1) put scalar(jn, jn, 1, 1, &[]);
    laenderinformation_auslandsueberweisung_ohne_meldeteil: list(1, 0, 99) put scalar(an, an, 1, 99, &[]);
);
value_serde!(ParameterAuslandsueberweisungOhneMeldeteilV2, Group, group);
record!(ParameterAuslandsueberweisungV1,
    maximale_anzahl_tsaetze: u64,
);
value_record!(ParameterAuslandsueberweisungV1, Group,
    maximale_anzahl_tsaetze: required(1) put scalar(num, num, 1, 4, &[]);
);
value_serde!(ParameterAuslandsueberweisungV1, Group, group);
record!(ParameterAuslandsueberweisungV2,
    parameter_dtazvversion_auslandueberweisung: Vec<ParameterDtazvversionAuslandueberweisungV1>,
);
value_record!(ParameterAuslandsueberweisungV2, Group,
    parameter_dtazvversion_auslandueberweisung: list(7, 1, usize::MAX) nested group(ParameterDtazvversionAuslandueberweisungV1);
);
value_serde!(ParameterAuslandsueberweisungV2, Group, group);
record!(ParameterAusloesenVonCtransaktionenV1,
    erlaubte_sepaauftragsart: String,
    maximale_anzahl_referenzen: Option<u64>,
);
value_record!(ParameterAusloesenVonCtransaktionenV1, Group,
    erlaubte_sepaauftragsart: required(1) put scalar(an, an, 1, 1, &["1", "2", "3"]);
    maximale_anzahl_referenzen: optional(1) put scalar(num, num, 1, 5, &[]);
);
value_serde!(ParameterAusloesenVonCtransaktionenV1, Group, group);
record!(ParameterBestandDauerauftraegePrepaidkarteLadenV1,
    eingabe_anzahl_eintraege_erlaubt: bool,
);
value_record!(ParameterBestandDauerauftraegePrepaidkarteLadenV1, Group,
    eingabe_anzahl_eintraege_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
);
value_serde!(
    ParameterBestandDauerauftraegePrepaidkarteLadenV1,
    Group,
    group
);
record!(ParameterBestandTerminierterSepaeinzellastschriftenV2,
    eingabe_anzahl_eintraege_erlaubt: bool,
    zeitraum_moeglich: bool,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterBestandTerminierterSepaeinzellastschriftenV2, Group,
    eingabe_anzahl_eintraege_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    zeitraum_moeglich: required(1) put scalar(jn, jn, 1, 1, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 9) put scalar(an, an, 1, 256, &[]);
);
value_serde!(
    ParameterBestandTerminierterSepaeinzellastschriftenV2,
    Group,
    group
);
record!(ParameterBestandTerminierterSepafirmeneinzellastschriftenV2,
    eingabe_anzahl_eintraege_erlaubt: bool,
    zeitraum_moeglich: bool,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterBestandTerminierterSepafirmeneinzellastschriftenV2, Group,
    eingabe_anzahl_eintraege_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    zeitraum_moeglich: required(1) put scalar(jn, jn, 1, 1, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 9) put scalar(an, an, 1, 256, &[]);
);
value_serde!(
    ParameterBestandTerminierterSepafirmeneinzellastschriftenV2,
    Group,
    group
);
record!(ParameterBestandTerminierterSepaueberweisungenV2,
    eingabe_anzahl_eintraege_erlaubt: bool,
    zeitraum_moeglich: bool,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterBestandTerminierterSepaueberweisungenV2, Group,
    eingabe_anzahl_eintraege_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    zeitraum_moeglich: required(1) put scalar(jn, jn, 1, 1, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 9) put scalar(an, an, 1, 256, &[]);
);
value_serde!(
    ParameterBestandTerminierterSepaueberweisungenV2,
    Group,
    group
);
record!(ParameterDauerauftragPrepaidkarteLadenEinrichtenV1,
    minimale_vorlaufzeit: u64,
    maximale_vorlaufzeit: u64,
    turnus_in_monaten: String,
    ausfuehrungstage_pro_monat: String,
    turnus_in_wochen: Option<String>,
    ausfuehrungstage_pro_woche: Option<String>,
    providermerkmale: Vec<ProvidermerkmaleV1>,
);
value_record!(ParameterDauerauftragPrepaidkarteLadenEinrichtenV1, Group,
    minimale_vorlaufzeit: required(1) put scalar(num, num, 1, 4, &[]);
    maximale_vorlaufzeit: required(1) put scalar(num, num, 1, 4, &[]);
    turnus_in_monaten: required(1) put scalar(dig, dig, 1, 24, &[]);
    ausfuehrungstage_pro_monat: required(1) put scalar(dig, dig, 1, 64, &[]);
    turnus_in_wochen: optional(1) put scalar(dig, dig, 1, 104, &[]);
    ausfuehrungstage_pro_woche: optional(1) put scalar(dig, dig, 1, 7, &[]);
    providermerkmale: list(7, 1, 99) nested group(ProvidermerkmaleV1);
);
value_serde!(
    ParameterDauerauftragPrepaidkarteLadenEinrichtenV1,
    Group,
    group
);
record!(ParameterDepotaufstellungV2,
    eingabe_anzahl_eintraege_erlaubt: bool,
    waehrung_der_depotaufstellung_waehlbar: bool,
    kursqualitaet_waehlbar: bool,
);
value_record!(ParameterDepotaufstellungV2, Group,
    eingabe_anzahl_eintraege_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    waehrung_der_depotaufstellung_waehlbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    kursqualitaet_waehlbar: required(1) put scalar(jn, jn, 1, 1, &[]);
);
value_serde!(ParameterDepotaufstellungV2, Group, group);
record!(ParameterDevisenkurseV1,
    abrechnungswaehrung_landeswaehrung_erlaubt: bool,
    abrechnungswaehrung_euro_erlaubt: bool,
);
value_record!(ParameterDevisenkurseV1, Group,
    abrechnungswaehrung_landeswaehrung_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    abrechnungswaehrung_euro_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
);
value_serde!(ParameterDevisenkurseV1, Group, group);
record!(ParameterDokumentAnfordernV1,
    formatinformation_codiert: Vec<String>,
);
value_record!(ParameterDokumentAnfordernV1, Group,
    formatinformation_codiert: list(1, 1, 99) put scalar(an, an, 1, 30, &[]);
);
value_serde!(ParameterDokumentAnfordernV1, Group, group);
record!(ParameterDokumentSendenV1,
    formatinformation_codiert: Vec<String>,
);
value_record!(ParameterDokumentSendenV1, Group,
    formatinformation_codiert: list(1, 1, 99) put scalar(an, an, 1, 30, &[]);
);
value_serde!(ParameterDokumentSendenV1, Group, group);
record!(ParameterDtazvversionAuslandueberweisungV1,
    dtazv_handbuch: u64,
    maximale_anzahl_tsaetze: u64,
    meldepflichtgrenzbetrag: Decimal,
    unterstuetzte_meldesaetze: Option<String>,
    zugelassene_weisungsschluessel: Option<String>,
    maximale_anzahl_der_zugelassenen_weisungschluessel: Option<u64>,
    erlaubte_zahlungsarten: Option<String>,
);
value_record!(ParameterDtazvversionAuslandueberweisungV1, Group,
    dtazv_handbuch: required(1) put scalar(num, num, 4, 4, &[]);
    maximale_anzahl_tsaetze: required(1) put scalar(num, num, 1, 4, &[]);
    meldepflichtgrenzbetrag: required(1) put scalar(parsed, wrt, 1, 15, &[]);
    unterstuetzte_meldesaetze: optional(1) put scalar(an, an, 1, 16, &[]);
    zugelassene_weisungsschluessel: optional(1) put scalar(an, an, 1, 64, &[]);
    maximale_anzahl_der_zugelassenen_weisungschluessel: optional(1) put scalar(num, num, 1, 1, &[]);
    erlaubte_zahlungsarten: optional(1) put scalar(an, an, 1, 64, &[]);
);
value_serde!(ParameterDtazvversionAuslandueberweisungV1, Group, group);
record!(ParameterEilzahlungV1,
    zulaessige_purpose_codes: Option<String>,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterEilzahlungV1, Group,
    zulaessige_purpose_codes: optional(1) put scalar(an, an, 1, 4096, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 9) put scalar(an, an, 1, 256, &[]);
);
value_serde!(ParameterEilzahlungV1, Group, group);
record!(ParameterEintraegeEinerPsd2WhitelistAbrufenV1,
    eigene_kontoverbindung_erforderlich: bool,
    eingabe_anzahl_eintraege_erlaubt: bool,
);
value_record!(ParameterEintraegeEinerPsd2WhitelistAbrufenV1, Group,
    eigene_kontoverbindung_erforderlich: required(1) put scalar(jn, jn, 1, 1, &[]);
    eingabe_anzahl_eintraege_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
);
value_serde!(ParameterEintraegeEinerPsd2WhitelistAbrufenV1, Group, group);
record!(ParameterEintragAusEinerPsd2WhitelistLoeschenV1,
    eigene_kontoverbindung_erforderlich: bool,
    senden_der_whitelistdaten_erforderlich: bool,
    alle_eintraege_loeschen_erlaubt: bool,
);
value_record!(ParameterEintragAusEinerPsd2WhitelistLoeschenV1, Group,
    eigene_kontoverbindung_erforderlich: required(1) put scalar(jn, jn, 1, 1, &[]);
    senden_der_whitelistdaten_erforderlich: required(1) put scalar(jn, jn, 1, 1, &[]);
    alle_eintraege_loeschen_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
);
value_serde!(
    ParameterEintragAusEinerPsd2WhitelistLoeschenV1,
    Group,
    group
);
record!(ParameterEintragEinesRegistriertenDrittdienstleistersWiderrufenV1,
    eigene_kontoverbindung_erforderlich: bool,
    nur_abonnement_widerrufen_erlaubt: bool,
);
value_record!(ParameterEintragEinesRegistriertenDrittdienstleistersWiderrufenV1, Group,
    eigene_kontoverbindung_erforderlich: required(1) put scalar(jn, jn, 1, 1, &[]);
    nur_abonnement_widerrufen_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
);
value_serde!(
    ParameterEintragEinesRegistriertenDrittdienstleistersWiderrufenV1,
    Group,
    group
);
record!(ParameterEintragInEinerPsd2WhitelistAendernV1,
    eigene_kontoverbindung_erforderlich: bool,
);
value_record!(ParameterEintragInEinerPsd2WhitelistAendernV1, Group,
    eigene_kontoverbindung_erforderlich: required(1) put scalar(jn, jn, 1, 1, &[]);
);
value_serde!(ParameterEintragInEinerPsd2WhitelistAendernV1, Group, group);
record!(ParameterEintragInEinerPsd2WhitelistAnlegenV1,
    eigene_kontoverbindung_erforderlich: bool,
);
value_record!(ParameterEintragInEinerPsd2WhitelistAnlegenV1, Group,
    eigene_kontoverbindung_erforderlich: required(1) put scalar(jn, jn, 1, 1, &[]);
);
value_serde!(ParameterEintragInEinerPsd2WhitelistAnlegenV1, Group, group);
record!(ParameterEpaymentvertragAenderungPasswortV1,
    minimale_laenge_passwort: u64,
    maximale_laenge_passwort: u64,
    erlaubte_zeichen: Option<String>,
);
value_record!(ParameterEpaymentvertragAenderungPasswortV1, Group,
    minimale_laenge_passwort: required(1) put scalar(num, num, 1, 2, &[]);
    maximale_laenge_passwort: required(1) put scalar(num, num, 1, 2, &[]);
    erlaubte_zeichen: optional(1) put scalar(an, an, 1, 99, &[]);
);
value_serde!(ParameterEpaymentvertragAenderungPasswortV1, Group, group);
record!(ParameterEpaymentvertragEntsperrenStatusAendernV1,
    erlaubte_codierung_entsperren_status_aendern: Vec<String>,
);
value_record!(ParameterEpaymentvertragEntsperrenStatusAendernV1, Group,
    erlaubte_codierung_entsperren_status_aendern: list(1, 1, 3) put scalar(an, an, 1, 1, &["D", "E", "S"]);
);
value_serde!(
    ParameterEpaymentvertragEntsperrenStatusAendernV1,
    Group,
    group
);
record!(ParameterEpaymentvertragRegistrierungV1,
    bestaetigungstext_strukturiert: bool,
    willenserklaerung_erforderlich: bool,
    offline_autorisierungslimit_erforderlich: bool,
    urlteilnahmebedingungen: Option<String>,
    linktext_zu_urlteilnahmebedingungen: Option<String>,
);
value_record!(ParameterEpaymentvertragRegistrierungV1, Group,
    bestaetigungstext_strukturiert: required(1) put scalar(jn, jn, 1, 1, &[]);
    willenserklaerung_erforderlich: required(1) put scalar(jn, jn, 1, 1, &[]);
    offline_autorisierungslimit_erforderlich: required(1) put scalar(jn, jn, 1, 1, &[]);
    urlteilnahmebedingungen: optional(1) put scalar(an, an, 1, 2000, &[]);
    linktext_zu_urlteilnahmebedingungen: optional(1) put scalar(an, an, 1, 256, &[]);
);
value_serde!(ParameterEpaymentvertragRegistrierungV1, Group, group);
record!(ParameterFestgeldkonditionenV1,
    waehrung_der_konditionen: Vec<CurrencyCode>,
);
value_record!(ParameterFestgeldkonditionenV1, Group,
    waehrung_der_konditionen: list(1, 1, 99) put scalar(parsed, an.as_str, 3, 3, &[]);
);
value_serde!(ParameterFestgeldkonditionenV1, Group, group);
record!(ParameterFestgeldneuanlageV3,
    bestehendes_anlagekonto_erlaubt: bool,
    abweichendes_ausbuchungskonto_erlaubt: bool,
    abweichendes_zinsgutschriftkonto_erlaubt: bool,
    kontoauszugskennzeichen: Vec<String>,
);
value_record!(ParameterFestgeldneuanlageV3, Group,
    bestehendes_anlagekonto_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    abweichendes_ausbuchungskonto_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    abweichendes_zinsgutschriftkonto_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    kontoauszugskennzeichen: list(1, 0, 9) put scalar(an, an, 1, 1, &["1", "2"]);
);
value_serde!(ParameterFestgeldneuanlageV3, Group, group);
record!(ParameterFestpreisangeboteV3,
    zulaessige_wertpapiergruppe: Vec<String>,
);
value_record!(ParameterFestpreisangeboteV3, Group,
    zulaessige_wertpapiergruppe: list(1, 0, 99) put scalar(an, an, 1, 35, &[]);
);
value_serde!(ParameterFestpreisangeboteV3, Group, group);
record!(ParameterFestpreisorderV2,
    wichtige_informationen_verpflichtend: bool,
    abweichendes_verrechnungskonto_erlaubt: String,
    verrechnungskonto_verpflichtend: bool,
    telefonnummer_verpflichtend: bool,
    maximal_zulaessiger_auftragswert: Option<Amount>,
);
value_record!(ParameterFestpreisorderV2, Group,
    wichtige_informationen_verpflichtend: required(1) put scalar(jn, jn, 1, 1, &[]);
    abweichendes_verrechnungskonto_erlaubt: required(1) put scalar(an, an, 1, 1, &["0", "1", "2", "3", "4", "5", "6", "7", "8"]);
    verrechnungskonto_verpflichtend: required(1) put scalar(jn, jn, 1, 1, &[]);
    telefonnummer_verpflichtend: required(1) put scalar(jn, jn, 1, 1, &[]);
    maximal_zulaessiger_auftragswert: optional(2) nested group(Amount);
);
value_serde!(ParameterFestpreisorderV2, Group, group);
record!(ParameterFestpreisorderV3,
    wichtige_informationen_verpflichtend: bool,
    abweichendes_verrechnungskonto_erlaubt: String,
    verrechnungskonto_verpflichtend: bool,
    telefonnummer_verpflichtend: bool,
    maximal_zulaessiger_auftragswert: Option<Amount>,
    eingabe_anzahl_eintraege_erlaubt: bool,
    base64_kodiert: bool,
);
value_record!(ParameterFestpreisorderV3, Group,
    wichtige_informationen_verpflichtend: required(1) put scalar(jn, jn, 1, 1, &[]);
    abweichendes_verrechnungskonto_erlaubt: required(1) put scalar(an, an, 1, 1, &["0", "1", "2", "3", "4", "5", "6", "7", "8"]);
    verrechnungskonto_verpflichtend: required(1) put scalar(jn, jn, 1, 1, &[]);
    telefonnummer_verpflichtend: required(1) put scalar(jn, jn, 1, 1, &[]);
    maximal_zulaessiger_auftragswert: optional(2) nested group(Amount);
    eingabe_anzahl_eintraege_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    base64_kodiert: required(1) put scalar(jn, jn, 1, 1, &[]);
);
value_serde!(ParameterFestpreisorderV3, Group, group);
record!(ParameterFondsorderV2,
    wichtige_informationen_verpflichtend: bool,
    abweichendes_verrechnungskonto_erlaubt: String,
    verrechnungskonto_verpflichtend: bool,
    telefonnummer_verpflichtend: bool,
    wiederanlagerabatt_moeglich: bool,
    zulaessige_emittenten: Option<String>,
    maximal_zulaessiger_auftragswert: Option<Amount>,
    zulaessige_limitarten: Option<String>,
);
value_record!(ParameterFondsorderV2, Group,
    wichtige_informationen_verpflichtend: required(1) put scalar(jn, jn, 1, 1, &[]);
    abweichendes_verrechnungskonto_erlaubt: required(1) put scalar(an, an, 1, 1, &["0", "1", "2", "3", "4", "5", "6", "7", "8"]);
    verrechnungskonto_verpflichtend: required(1) put scalar(jn, jn, 1, 1, &[]);
    telefonnummer_verpflichtend: required(1) put scalar(jn, jn, 1, 1, &[]);
    wiederanlagerabatt_moeglich: required(1) put scalar(jn, jn, 1, 1, &[]);
    zulaessige_emittenten: optional(1) put scalar(an, an, 1, 200, &[]);
    maximal_zulaessiger_auftragswert: optional(2) nested group(Amount);
    zulaessige_limitarten: optional(1) put scalar(an, an, 1, 99, &[]);
);
value_serde!(ParameterFondsorderV2, Group, group);
record!(ParameterFondsorderV3,
    wichtige_informationen_verpflichtend: bool,
    abweichendes_verrechnungskonto_erlaubt: String,
    verrechnungskonto_verpflichtend: bool,
    telefonnummer_verpflichtend: bool,
    wiederanlagerabatt_moeglich: bool,
    zulaessige_emittenten: Option<String>,
    maximal_zulaessiger_auftragswert: Option<Amount>,
    zulaessige_limitarten: Option<String>,
    eingabe_anzahl_eintraege_erlaubt: bool,
    base64_kodiert: bool,
);
value_record!(ParameterFondsorderV3, Group,
    wichtige_informationen_verpflichtend: required(1) put scalar(jn, jn, 1, 1, &[]);
    abweichendes_verrechnungskonto_erlaubt: required(1) put scalar(an, an, 1, 1, &["0", "1", "2", "3", "4", "5", "6", "7", "8"]);
    verrechnungskonto_verpflichtend: required(1) put scalar(jn, jn, 1, 1, &[]);
    telefonnummer_verpflichtend: required(1) put scalar(jn, jn, 1, 1, &[]);
    wiederanlagerabatt_moeglich: required(1) put scalar(jn, jn, 1, 1, &[]);
    zulaessige_emittenten: optional(1) put scalar(an, an, 1, 200, &[]);
    maximal_zulaessiger_auftragswert: optional(2) nested group(Amount);
    zulaessige_limitarten: optional(1) put scalar(an, an, 1, 99, &[]);
    eingabe_anzahl_eintraege_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    base64_kodiert: required(1) put scalar(jn, jn, 1, 1, &[]);
);
value_serde!(ParameterFondsorderV3, Group, group);
record!(ParameterFreistellungsdatenV1,
    konto_depotnummer_erlaubt: bool,
);
value_record!(ParameterFreistellungsdatenV1, Group,
    konto_depotnummer_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
);
value_serde!(ParameterFreistellungsdatenV1, Group, group);
record!(ParameterFreistellungsdatenV2,
    konto_depotnummer_erlaubt: bool,
    alle_institute_erlaubt: bool,
    eingabe_anzahl_eintraege_erlaubt: bool,
    institutsmerkmale: Vec<InstitutsmerkmaleV1>,
);
value_record!(ParameterFreistellungsdatenV2, Group,
    konto_depotnummer_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    alle_institute_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    eingabe_anzahl_eintraege_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    institutsmerkmale: list(2, 0, 99) nested group(InstitutsmerkmaleV1);
);
value_serde!(ParameterFreistellungsdatenV2, Group, group);
record!(ParameterGastmeldungV1,
    maximale_laenge: u64,
);
value_record!(ParameterGastmeldungV1, Group,
    maximale_laenge: required(1) put scalar(bounded, bounded, 1, 4, &[], 1..=u64::MAX);
);
value_serde!(ParameterGastmeldungV1, Group, group);
record!(ParameterKartensperreV2,
    zulaessige_karte: Vec<String>,
);
value_record!(ParameterKartensperreV2, Group,
    zulaessige_karte: list(1, 1, 99) put scalar(an, an, 1, 40, &[]);
);
value_serde!(ParameterKartensperreV2, Group, group);
record!(ParameterKontoauszugCamtV1,
    kontoauszugsnummer_erlaubt: bool,
    quittierung_benoetigt: bool,
    eingabe_anzahl_eintraege_erlaubt: bool,
    unterstuetzte_camtdatenformate: Vec<String>,
);
value_record!(ParameterKontoauszugCamtV1, Group,
    kontoauszugsnummer_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    quittierung_benoetigt: required(1) put scalar(jn, jn, 1, 1, &[]);
    eingabe_anzahl_eintraege_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    unterstuetzte_camtdatenformate: list(1, 1, 99) put scalar(an, an, 1, 256, &[]);
);
value_serde!(ParameterKontoauszugCamtV1, Group, group);
record!(ParameterKontoauszugV2,
    kontoauszugsnummer_erlaubt: bool,
    quittierung_benoetigt: bool,
    eingabe_anzahl_eintraege_erlaubt: bool,
    unterstuetzte_kontoauszugsformate: Vec<StatementFormat>,
);
value_record!(ParameterKontoauszugV2, Group,
    kontoauszugsnummer_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    quittierung_benoetigt: required(1) put scalar(jn, jn, 1, 1, &[]);
    eingabe_anzahl_eintraege_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    unterstuetzte_kontoauszugsformate: list(1, 1, 9) put scalar(parsed, an.as_str, 1, 1, &["1", "2", "3"]);
);
value_serde!(ParameterKontoauszugV2, Group, group);
record!(ParameterKontoumsaetzeNeuCamtV1,
    speicherzeitraum: u64,
    eingabe_anzahl_eintraege_erlaubt: bool,
    alle_konten_erlaubt: bool,
    unterstuetzte_camtdatenformate: Vec<String>,
);
value_record!(ParameterKontoumsaetzeNeuCamtV1, Group,
    speicherzeitraum: required(1) put scalar(bounded, bounded, 1, 4, &[], 1..=u64::MAX);
    eingabe_anzahl_eintraege_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    alle_konten_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    unterstuetzte_camtdatenformate: list(1, 1, 99) put scalar(an, an, 1, 256, &[]);
);
value_serde!(ParameterKontoumsaetzeNeuCamtV1, Group, group);
record!(ParameterKundenmeldungV1,
    maximale_laenge: u64,
);
value_record!(ParameterKundenmeldungV1, Group,
    maximale_laenge: required(1) put scalar(bounded, bounded, 1, 4, &[], 1..=u64::MAX);
);
value_serde!(ParameterKundenmeldungV1, Group, group);
record!(ParameterListeNeuemissionenV1,
    zulaessige_emissionsfilter: Vec<u64>,
);
value_record!(ParameterListeNeuemissionenV1, Group,
    zulaessige_emissionsfilter: list(1, 1, 9) put scalar(num, num, 1, 1, &[]);
);
value_serde!(ParameterListeNeuemissionenV1, Group, group);
record!(ParameterLoeschungTerminierterSepafirmeneinzellastschriftV1,
    senden_der_auftragsdaten_erforderlich: bool,
);
value_record!(ParameterLoeschungTerminierterSepafirmeneinzellastschriftV1, Group,
    senden_der_auftragsdaten_erforderlich: required(1) put scalar(jn, jn, 1, 1, &[]);
);
value_serde!(
    ParameterLoeschungTerminierterSepafirmeneinzellastschriftV1,
    Group,
    group
);
record!(ParameterNeuemissionZeichnenV2,
    wichtige_informationen_verpflichtend: bool,
    beguenstigter_moeglich: bool,
    abweichendes_verrechnungskonto_erlaubt: String,
    verrechnungskonto_verpflichtend: bool,
    telefonnummer_verpflichtend: bool,
    maximal_zulaessiger_auftragswert: Option<Amount>,
);
value_record!(ParameterNeuemissionZeichnenV2, Group,
    wichtige_informationen_verpflichtend: required(1) put scalar(jn, jn, 1, 1, &[]);
    beguenstigter_moeglich: required(1) put scalar(jn, jn, 1, 1, &[]);
    abweichendes_verrechnungskonto_erlaubt: required(1) put scalar(an, an, 1, 1, &["0", "1", "2", "3", "4", "5", "6", "7", "8"]);
    verrechnungskonto_verpflichtend: required(1) put scalar(jn, jn, 1, 1, &[]);
    telefonnummer_verpflichtend: required(1) put scalar(jn, jn, 1, 1, &[]);
    maximal_zulaessiger_auftragswert: optional(2) nested group(Amount);
);
value_serde!(ParameterNeuemissionZeichnenV2, Group, group);
record!(ParameterNeuemissionZeichnenV3,
    wichtige_informationen_verpflichtend: bool,
    beguenstigter_moeglich: bool,
    abweichendes_verrechnungskonto_erlaubt: String,
    verrechnungskonto_verpflichtend: bool,
    telefonnummer_verpflichtend: bool,
    maximal_zulaessiger_auftragswert: Option<Amount>,
    eingabe_anzahl_eintraege_erlaubt: bool,
    base64_kodiert: bool,
);
value_record!(ParameterNeuemissionZeichnenV3, Group,
    wichtige_informationen_verpflichtend: required(1) put scalar(jn, jn, 1, 1, &[]);
    beguenstigter_moeglich: required(1) put scalar(jn, jn, 1, 1, &[]);
    abweichendes_verrechnungskonto_erlaubt: required(1) put scalar(an, an, 1, 1, &["0", "1", "2", "3", "4", "5", "6", "7", "8"]);
    verrechnungskonto_verpflichtend: required(1) put scalar(jn, jn, 1, 1, &[]);
    telefonnummer_verpflichtend: required(1) put scalar(jn, jn, 1, 1, &[]);
    maximal_zulaessiger_auftragswert: optional(2) nested group(Amount);
    eingabe_anzahl_eintraege_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    base64_kodiert: required(1) put scalar(jn, jn, 1, 1, &[]);
);
value_serde!(ParameterNeuemissionZeichnenV3, Group, group);
record!(ParameterPostfachnachrichtAbrufenV1,
    eingabe_anzahl_eintraege_erlaubt: bool,
    quittierung_fallweise_benoetigt: bool,
    formattyp_erlaubt: bool,
    alle_dokumente_erlaubt: bool,
    formatinformation_codiert: Vec<String>,
);
value_record!(ParameterPostfachnachrichtAbrufenV1, Group,
    eingabe_anzahl_eintraege_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    quittierung_fallweise_benoetigt: required(1) put scalar(jn, jn, 1, 1, &[]);
    formattyp_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    alle_dokumente_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    formatinformation_codiert: list(1, 1, 99) put scalar(an, an, 1, 23, &[]);
);
value_serde!(ParameterPostfachnachrichtAbrufenV1, Group, group);
record!(ParameterPostfachnachrichtAbrufenV2,
    eingabe_anzahl_eintraege_erlaubt: bool,
    quittierung_fallweise_benoetigt: bool,
    formattyp_erlaubt: bool,
    alle_dokumente_erlaubt: bool,
    konversation_erlaubt: bool,
    formatinformation_codiert: Vec<String>,
);
value_record!(ParameterPostfachnachrichtAbrufenV2, Group,
    eingabe_anzahl_eintraege_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    quittierung_fallweise_benoetigt: required(1) put scalar(jn, jn, 1, 1, &[]);
    formattyp_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    alle_dokumente_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    konversation_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    formatinformation_codiert: list(1, 1, 99) put scalar(an, an, 1, 23, &[]);
);
value_serde!(ParameterPostfachnachrichtAbrufenV2, Group, group);
record!(ParameterPostfachnachrichtenlisteAnfordernV1,
    nachrichtentyp_erlaubt: bool,
    eingabe_anzahl_eintraege_erlaubt: bool,
    nachrichtentyp_codiert: Vec<String>,
);
value_record!(ParameterPostfachnachrichtenlisteAnfordernV1, Group,
    nachrichtentyp_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    eingabe_anzahl_eintraege_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    nachrichtentyp_codiert: list(1, 1, 99) put scalar(an, an, 1, 64, &[]);
);
value_serde!(ParameterPostfachnachrichtenlisteAnfordernV1, Group, group);
record!(ParameterPostfachnachrichtenlisteAnfordernV2,
    nachrichtentyp_erlaubt: bool,
    eingabe_anzahl_eintraege_erlaubt: bool,
    postfachid_moeglich: bool,
    dokumentenstatus_erlaubt: bool,
    zeitraum_moeglich: bool,
    nachrichtentyp_codiert: Vec<String>,
);
value_record!(ParameterPostfachnachrichtenlisteAnfordernV2, Group,
    nachrichtentyp_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    eingabe_anzahl_eintraege_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    postfachid_moeglich: required(1) put scalar(jn, jn, 1, 1, &[]);
    dokumentenstatus_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    zeitraum_moeglich: required(1) put scalar(jn, jn, 1, 1, &[]);
    nachrichtentyp_codiert: list(1, 1, 99) put scalar(an, an, 1, 64, &[]);
);
value_serde!(ParameterPostfachnachrichtenlisteAnfordernV2, Group, group);
record!(ParameterPrepaidkarteLadenV1,
    providermerkmale: Vec<ProvidermerkmaleV1>,
);
value_record!(ParameterPrepaidkarteLadenV1, Group,
    providermerkmale: list(7, 1, 99) nested group(ProvidermerkmaleV1);
);
value_serde!(ParameterPrepaidkarteLadenV1, Group, group);
record!(ParameterRegistrierteDrittdienstleisterAnzeigenV1,
    eigene_kontoverbindung_erforderlich: bool,
    eingabe_anzahl_eintraege_erlaubt: bool,
    alle_konten_erlaubt: bool,
    zaehlerintervall: u64,
);
value_record!(ParameterRegistrierteDrittdienstleisterAnzeigenV1, Group,
    eigene_kontoverbindung_erforderlich: required(1) put scalar(jn, jn, 1, 1, &[]);
    eingabe_anzahl_eintraege_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    alle_konten_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    zaehlerintervall: required(1) put scalar(bounded, bounded, 1, 2, &[], 1..=u64::MAX);
);
value_serde!(
    ParameterRegistrierteDrittdienstleisterAnzeigenV1,
    Group,
    group
);
record!(ParameterRegistrierteDrittdienstleisterAnzeigenV2,
    eigene_kontoverbindung_erforderlich: bool,
    eingabe_anzahl_eintraege_erlaubt: bool,
    alle_konten_erlaubt: bool,
    tpprolle_erlaubt: bool,
    zaehlerintervall: u64,
);
value_record!(ParameterRegistrierteDrittdienstleisterAnzeigenV2, Group,
    eigene_kontoverbindung_erforderlich: required(1) put scalar(jn, jn, 1, 1, &[]);
    eingabe_anzahl_eintraege_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    alle_konten_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    tpprolle_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    zaehlerintervall: required(1) put scalar(bounded, bounded, 1, 2, &[], 1..=u64::MAX);
);
value_serde!(
    ParameterRegistrierteDrittdienstleisterAnzeigenV2,
    Group,
    group
);
record!(ParameterRegistrierteFintskundenprodukteAnzeigenV1,
    eigene_kontoverbindung_erforderlich: bool,
    eingabe_anzahl_eintraege_erlaubt: bool,
    alle_konten_erlaubt: bool,
    zaehlerintervall: u64,
);
value_record!(ParameterRegistrierteFintskundenprodukteAnzeigenV1, Group,
    eigene_kontoverbindung_erforderlich: required(1) put scalar(jn, jn, 1, 1, &[]);
    eingabe_anzahl_eintraege_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    alle_konten_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    zaehlerintervall: required(1) put scalar(bounded, bounded, 1, 2, &[], 1..=u64::MAX);
);
value_serde!(
    ParameterRegistrierteFintskundenprodukteAnzeigenV1,
    Group,
    group
);
record!(ParameterSammeleilzahlungV1,
    maximale_anzahl_credittransfertransactioninformation: u64,
    summenfeld_benoetigt: bool,
    einzelbuchung_erlaubt: bool,
    zulaessige_purpose_codes: Option<String>,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterSammeleilzahlungV1, Group,
    maximale_anzahl_credittransfertransactioninformation: required(1) put scalar(num, num, 1, 7, &[]);
    summenfeld_benoetigt: required(1) put scalar(jn, jn, 1, 1, &[]);
    einzelbuchung_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    zulaessige_purpose_codes: optional(1) put scalar(an, an, 1, 4096, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 9) put scalar(an, an, 1, 256, &[]);
);
value_serde!(ParameterSammeleilzahlungV1, Group, group);
record!(ParameterSepaCardClearingNachrichtEinreichenV1,
    summenfeld_benoetigt: bool,
    cutoffzeit: Option<Time>,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterSepaCardClearingNachrichtEinreichenV1, Group,
    summenfeld_benoetigt: required(1) put scalar(jn, jn, 1, 1, &[]);
    cutoffzeit: optional(1) put scalar(tim, tim, 6, 6, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 9) put scalar(an, an, 1, 256, &[]);
);
value_serde!(ParameterSepaCardClearingNachrichtEinreichenV1, Group, group);
record!(ParameterSepadauerauftragAendernV1,
    anzahl_terminierter_aenderungen: u64,
    minimale_vorlaufzeit: u64,
    maximale_vorlaufzeit: u64,
    creditoraccount_agent_aenderbar: bool,
    creditor_aenderbar: bool,
    instructedamount_aenderbar: bool,
    remittanceinformation_aenderbar: bool,
    erstes_ausfuehrungsdatum_aenderbar: bool,
    zeiteinheit_aenderbar: bool,
    turnus_aenderbar: bool,
    ausfuehrungstag_aenderbar: bool,
    letztes_ausfuehrungsdatum_aenderbar: bool,
    turnus_in_monaten: String,
    ausfuehrungstage_pro_monat: String,
    turnus_in_wochen: Option<String>,
    ausfuehrungstage_pro_woche: Option<String>,
);
value_record!(ParameterSepadauerauftragAendernV1, Group,
    anzahl_terminierter_aenderungen: required(1) put scalar(num, num, 1, 1, &[]);
    minimale_vorlaufzeit: required(1) put scalar(num, num, 1, 4, &[]);
    maximale_vorlaufzeit: required(1) put scalar(num, num, 1, 4, &[]);
    creditoraccount_agent_aenderbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    creditor_aenderbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    instructedamount_aenderbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    remittanceinformation_aenderbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    erstes_ausfuehrungsdatum_aenderbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    zeiteinheit_aenderbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    turnus_aenderbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    ausfuehrungstag_aenderbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    letztes_ausfuehrungsdatum_aenderbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    turnus_in_monaten: required(1) put scalar(dig, dig, 1, 24, &[]);
    ausfuehrungstage_pro_monat: required(1) put scalar(dig, dig, 1, 64, &[]);
    turnus_in_wochen: optional(1) put scalar(dig, dig, 1, 104, &[]);
    ausfuehrungstage_pro_woche: optional(1) put scalar(dig, dig, 1, 7, &[]);
);
value_serde!(ParameterSepadauerauftragAendernV1, Group, group);
record!(ParameterSepadauerauftragAussetzenV1,
    anzahl_terminierter_aussetzungen: u64,
    minimale_vorlaufzeit: u64,
    maximale_vorlaufzeit: u64,
    aussetzungseingabe: String,
    aussetzung_jaehrlich_wiederkehrend_erlaubt: bool,
    abweichender_betrag_erlaubt: bool,
);
value_record!(ParameterSepadauerauftragAussetzenV1, Group,
    anzahl_terminierter_aussetzungen: required(1) put scalar(num, num, 1, 1, &[]);
    minimale_vorlaufzeit: required(1) put scalar(num, num, 1, 4, &[]);
    maximale_vorlaufzeit: required(1) put scalar(num, num, 1, 4, &[]);
    aussetzungseingabe: required(1) put scalar(an, an, 1, 1, &["1", "2", "3"]);
    aussetzung_jaehrlich_wiederkehrend_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    abweichender_betrag_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
);
value_serde!(ParameterSepadauerauftragAussetzenV1, Group, group);
record!(ParameterSepadauerauftragEinrichtenV1,
    maximale_anzahl_verwendungszweckzeilen: u64,
    minimale_vorlaufzeit: u64,
    maximale_vorlaufzeit: u64,
    turnus_in_monaten: String,
    ausfuehrungstage_pro_monat: String,
    turnus_in_wochen: Option<String>,
    ausfuehrungstage_pro_woche: Option<String>,
);
value_record!(ParameterSepadauerauftragEinrichtenV1, Group,
    maximale_anzahl_verwendungszweckzeilen: required(1) put scalar(num, num, 1, 2, &[]);
    minimale_vorlaufzeit: required(1) put scalar(num, num, 1, 4, &[]);
    maximale_vorlaufzeit: required(1) put scalar(num, num, 1, 4, &[]);
    turnus_in_monaten: required(1) put scalar(dig, dig, 1, 24, &[]);
    ausfuehrungstage_pro_monat: required(1) put scalar(dig, dig, 1, 64, &[]);
    turnus_in_wochen: optional(1) put scalar(dig, dig, 1, 104, &[]);
    ausfuehrungstage_pro_woche: optional(1) put scalar(dig, dig, 1, 7, &[]);
);
value_serde!(ParameterSepadauerauftragEinrichtenV1, Group, group);
record!(ParameterSepadauerauftragsaenderungsvormerkungenV1,
    eingabe_anzahl_eintraege_erlaubt: bool,
);
value_record!(ParameterSepadauerauftragsaenderungsvormerkungenV1, Group,
    eingabe_anzahl_eintraege_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
);
value_serde!(
    ParameterSepadauerauftragsaenderungsvormerkungenV1,
    Group,
    group
);
record!(ParameterSepadauerauftragsbestandV1,
    eingabe_anzahl_eintraege_erlaubt: bool,
);
value_record!(ParameterSepadauerauftragsbestandV1, Group,
    eingabe_anzahl_eintraege_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
);
value_serde!(ParameterSepadauerauftragsbestandV1, Group, group);
record!(ParameterSepadauereinzellastschriftAendernV1,
    anzahl_terminierter_aenderungen: u64,
    minimale_vorlaufzeit: u64,
    maximale_vorlaufzeit: u64,
    kontoverbindung_zahlungspflichtiger_aenderbar: bool,
    name_zahlungspflichtiger_aenderbar: bool,
    betrag_aenderbar: bool,
    verwendungszweck_aenderbar: bool,
    erstes_ausfuehrungsdatum_aenderbar: bool,
    zeiteinheit_aenderbar: bool,
    turnus_aenderbar: bool,
    ausfuehrungstag_aenderbar: bool,
    letztes_ausfuehrungsdatum_aenderbar: bool,
    turnus_in_monaten: String,
    ausfuehrungstage_pro_monat: String,
    turnus_in_wochen: Option<String>,
    ausfuehrungstage_pro_woche: Option<String>,
    zulaessige_purpose_codes: Option<String>,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterSepadauereinzellastschriftAendernV1, Group,
    anzahl_terminierter_aenderungen: required(1) put scalar(num, num, 1, 1, &[]);
    minimale_vorlaufzeit: required(1) put scalar(num, num, 1, 4, &[]);
    maximale_vorlaufzeit: required(1) put scalar(num, num, 1, 4, &[]);
    kontoverbindung_zahlungspflichtiger_aenderbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    name_zahlungspflichtiger_aenderbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    betrag_aenderbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    verwendungszweck_aenderbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    erstes_ausfuehrungsdatum_aenderbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    zeiteinheit_aenderbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    turnus_aenderbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    ausfuehrungstag_aenderbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    letztes_ausfuehrungsdatum_aenderbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    turnus_in_monaten: required(1) put scalar(dig, dig, 1, 24, &[]);
    ausfuehrungstage_pro_monat: required(1) put scalar(dig, dig, 1, 64, &[]);
    turnus_in_wochen: optional(1) put scalar(dig, dig, 1, 104, &[]);
    ausfuehrungstage_pro_woche: optional(1) put scalar(dig, dig, 1, 7, &[]);
    zulaessige_purpose_codes: optional(1) put scalar(an, an, 1, 4096, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 9) put scalar(an, an, 1, 256, &[]);
);
value_serde!(ParameterSepadauereinzellastschriftAendernV1, Group, group);
record!(ParameterSepadauereinzellastschriftAussetzenV1,
    anzahl_terminierter_aussetzungen: u64,
    minimale_vorlaufzeit: u64,
    maximale_vorlaufzeit: u64,
    aussetzungseingabe: String,
    aussetzung_jaehrlich_wiederkehrend_erlaubt: bool,
    abweichender_betrag_erlaubt: bool,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterSepadauereinzellastschriftAussetzenV1, Group,
    anzahl_terminierter_aussetzungen: required(1) put scalar(num, num, 1, 1, &[]);
    minimale_vorlaufzeit: required(1) put scalar(num, num, 1, 4, &[]);
    maximale_vorlaufzeit: required(1) put scalar(num, num, 1, 4, &[]);
    aussetzungseingabe: required(1) put scalar(an, an, 1, 1, &["1", "2", "3"]);
    aussetzung_jaehrlich_wiederkehrend_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    abweichender_betrag_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 9) put scalar(an, an, 1, 256, &[]);
);
value_serde!(ParameterSepadauereinzellastschriftAussetzenV1, Group, group);
record!(ParameterSepadauereinzellastschriftEinrichtenV1,
    unterstuetzte_sepalastschriftarten: String,
    minimale_vorlaufzeit: u64,
    maximale_vorlaufzeit: u64,
    turnus_in_monaten: String,
    ausfuehrungstage_pro_monat: String,
    turnus_in_wochen: Option<String>,
    ausfuehrungstage_pro_woche: Option<String>,
    zulaessige_purpose_codes: Option<String>,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterSepadauereinzellastschriftEinrichtenV1, Group,
    unterstuetzte_sepalastschriftarten: required(1) put scalar(an, an, 1, 64, &[]);
    minimale_vorlaufzeit: required(1) put scalar(num, num, 1, 4, &[]);
    maximale_vorlaufzeit: required(1) put scalar(num, num, 1, 4, &[]);
    turnus_in_monaten: required(1) put scalar(dig, dig, 1, 24, &[]);
    ausfuehrungstage_pro_monat: required(1) put scalar(dig, dig, 1, 64, &[]);
    turnus_in_wochen: optional(1) put scalar(dig, dig, 1, 104, &[]);
    ausfuehrungstage_pro_woche: optional(1) put scalar(dig, dig, 1, 7, &[]);
    zulaessige_purpose_codes: optional(1) put scalar(an, an, 1, 4096, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 9) put scalar(an, an, 1, 256, &[]);
);
value_serde!(
    ParameterSepadauereinzellastschriftEinrichtenV1,
    Group,
    group
);
record!(ParameterSepadauereinzellastschriftLoeschenV1,
    minimale_vorlaufzeit: u64,
    maximale_vorlaufzeit: u64,
    loeschung_terminierbar: bool,
    senden_der_auftragsdaten_erforderlich: bool,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterSepadauereinzellastschriftLoeschenV1, Group,
    minimale_vorlaufzeit: required(1) put scalar(num, num, 1, 4, &[]);
    maximale_vorlaufzeit: required(1) put scalar(num, num, 1, 4, &[]);
    loeschung_terminierbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    senden_der_auftragsdaten_erforderlich: required(1) put scalar(jn, jn, 1, 1, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 9) put scalar(an, an, 1, 256, &[]);
);
value_serde!(ParameterSepadauereinzellastschriftLoeschenV1, Group, group);
record!(ParameterSepadauereinzellastschriftaenderungsvormerkungenAbrufenV1,
    eingabe_anzahl_eintraege_erlaubt: bool,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterSepadauereinzellastschriftaenderungsvormerkungenAbrufenV1, Group,
    eingabe_anzahl_eintraege_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 9) put scalar(an, an, 1, 256, &[]);
);
value_serde!(
    ParameterSepadauereinzellastschriftaenderungsvormerkungenAbrufenV1,
    Group,
    group
);
record!(ParameterSepadauereinzellastschriftbestandAbrufenV1,
    eingabe_anzahl_eintraege_erlaubt: bool,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterSepadauereinzellastschriftbestandAbrufenV1, Group,
    eingabe_anzahl_eintraege_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 9) put scalar(an, an, 1, 256, &[]);
);
value_serde!(
    ParameterSepadauereinzellastschriftbestandAbrufenV1,
    Group,
    group
);
record!(ParameterSepainstantPaymentSammelzahlungStatusV1,
    mindestwartezeit_sammelzahlung: u64,
    unterstuetze_payment_status_report_datenformate: String,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterSepainstantPaymentSammelzahlungStatusV1, Group,
    mindestwartezeit_sammelzahlung: required(1) put scalar(num, num, 1, 3, &[]);
    unterstuetze_payment_status_report_datenformate: required(1) put scalar(an, an, 1, 1024, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 9) put scalar(an, an, 1, 256, &[]);
);
value_serde!(
    ParameterSepainstantPaymentSammelzahlungStatusV1,
    Group,
    group
);
record!(ParameterSepainstantPaymentSammelzahlungV1,
    maximale_anzahl_credittransfertransactioninformation: u64,
    summenfeld_benoetigt: bool,
    zulaessige_purpose_codes: Option<String>,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterSepainstantPaymentSammelzahlungV1, Group,
    maximale_anzahl_credittransfertransactioninformation: required(1) put scalar(num, num, 1, 7, &[]);
    summenfeld_benoetigt: required(1) put scalar(jn, jn, 1, 1, &[]);
    zulaessige_purpose_codes: optional(1) put scalar(an, an, 1, 4096, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 9) put scalar(an, an, 1, 256, &[]);
);
value_serde!(ParameterSepainstantPaymentSammelzahlungV1, Group, group);
record!(ParameterSepainstantPaymentSammelzahlungV2,
    maximale_anzahl_credittransfertransactioninformation: u64,
    summenfeld_benoetigt: bool,
    umwandlung_nach_sepaueberweisung_zulaessig_erlaubt: bool,
    zulaessige_purpose_codes: Option<String>,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterSepainstantPaymentSammelzahlungV2, Group,
    maximale_anzahl_credittransfertransactioninformation: required(1) put scalar(num, num, 1, 7, &[]);
    summenfeld_benoetigt: required(1) put scalar(jn, jn, 1, 1, &[]);
    umwandlung_nach_sepaueberweisung_zulaessig_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    zulaessige_purpose_codes: optional(1) put scalar(an, an, 1, 4096, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 9) put scalar(an, an, 1, 256, &[]);
);
value_serde!(ParameterSepainstantPaymentSammelzahlungV2, Group, group);
record!(ParameterSepainstantPaymentStatusV1,
    mindestwartezeit: u64,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterSepainstantPaymentStatusV1, Group,
    mindestwartezeit: required(1) put scalar(num, num, 1, 2, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 9) put scalar(an, an, 1, 256, &[]);
);
value_serde!(ParameterSepainstantPaymentStatusV1, Group, group);
record!(ParameterSepainstantPaymentZahlungV1,
    zulaessige_purpose_codes: Option<String>,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterSepainstantPaymentZahlungV1, Group,
    zulaessige_purpose_codes: optional(1) put scalar(an, an, 1, 4096, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 9) put scalar(an, an, 1, 256, &[]);
);
value_serde!(ParameterSepainstantPaymentZahlungV1, Group, group);
record!(ParameterSepainstantPaymentZahlungV2,
    umwandlung_nach_sepaueberweisung_zulaessig_erlaubt: bool,
    zulaessige_purpose_codes: Option<String>,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterSepainstantPaymentZahlungV2, Group,
    umwandlung_nach_sepaueberweisung_zulaessig_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    zulaessige_purpose_codes: optional(1) put scalar(an, an, 1, 4096, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 9) put scalar(an, an, 1, 256, &[]);
);
value_serde!(ParameterSepainstantPaymentZahlungV2, Group, group);
record!(ParameterSepakontoverbindungAnfordernV1,
    einzelkontenabruf_erlaubt: bool,
    nationale_kontoverbindung_erlaubt: bool,
    strukturierter_verwendungszweck_erlaubt: bool,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterSepakontoverbindungAnfordernV1, Group,
    einzelkontenabruf_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    nationale_kontoverbindung_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    strukturierter_verwendungszweck_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 99) put scalar(an, an, 1, 256, &[]);
);
value_serde!(ParameterSepakontoverbindungAnfordernV1, Group, group);
record!(ParameterSepakontoverbindungAnfordernV2,
    einzelkontenabruf_erlaubt: bool,
    nationale_kontoverbindung_erlaubt: bool,
    strukturierter_verwendungszweck_erlaubt: bool,
    eingabe_anzahl_eintraege_erlaubt: bool,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterSepakontoverbindungAnfordernV2, Group,
    einzelkontenabruf_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    nationale_kontoverbindung_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    strukturierter_verwendungszweck_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    eingabe_anzahl_eintraege_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 99) put scalar(an, an, 1, 256, &[]);
);
value_serde!(ParameterSepakontoverbindungAnfordernV2, Group, group);
record!(ParameterSepakontoverbindungAnfordernV3,
    einzelkontenabruf_erlaubt: bool,
    nationale_kontoverbindung_erlaubt: bool,
    strukturierter_verwendungszweck_erlaubt: bool,
    eingabe_anzahl_eintraege_erlaubt: bool,
    anzahl_reservierter_verwendungszweckstellen: u64,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterSepakontoverbindungAnfordernV3, Group,
    einzelkontenabruf_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    nationale_kontoverbindung_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    strukturierter_verwendungszweck_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    eingabe_anzahl_eintraege_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    anzahl_reservierter_verwendungszweckstellen: required(1) put scalar(num, num, 1, 2, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 99) put scalar(an, an, 1, 256, &[]);
);
value_serde!(ParameterSepakontoverbindungAnfordernV3, Group, group);
record!(ParameterSepalastschriftwiderspruchV1,
    senden_der_auftragsdaten_erforderlich: bool,
    rueckgabepreis: Option<Amount>,
);
value_record!(ParameterSepalastschriftwiderspruchV1, Group,
    senden_der_auftragsdaten_erforderlich: required(1) put scalar(jn, jn, 1, 1, &[]);
    rueckgabepreis: optional(2) nested group(Amount);
);
value_serde!(ParameterSepalastschriftwiderspruchV1, Group, group);
record!(ParameterSepasammelueberweisungV1,
    maximale_anzahl_credittransfertransactioninformation: u64,
    summenfeld_benoetigt: bool,
    einzelbuchung_erlaubt: bool,
);
value_record!(ParameterSepasammelueberweisungV1, Group,
    maximale_anzahl_credittransfertransactioninformation: required(1) put scalar(num, num, 1, 7, &[]);
    summenfeld_benoetigt: required(1) put scalar(jn, jn, 1, 1, &[]);
    einzelbuchung_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
);
value_serde!(ParameterSepasammelueberweisungV1, Group, group);
record!(ParameterSepastatusreportV1,
    eingabe_anzahl_eintraege_erlaubt: bool,
    zeitraum_moeglich: bool,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterSepastatusreportV1, Group,
    eingabe_anzahl_eintraege_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    zeitraum_moeglich: required(1) put scalar(jn, jn, 1, 1, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 9) put scalar(an, an, 1, 256, &[]);
);
value_serde!(ParameterSepastatusreportV1, Group, group);
record!(ParameterSepaueberweisungAufEinEmpfaengerkontoV1,
    zulaessige_purpose_codes: String,
    unterstuetzte_sepa_datenformate: Vec<String>,
);
value_record!(ParameterSepaueberweisungAufEinEmpfaengerkontoV1, Group,
    zulaessige_purpose_codes: required(1) put scalar(an, an, 1, 4096, &[]);
    unterstuetzte_sepa_datenformate: list(1, 0, 9) put scalar(an, an, 1, 256, &[]);
);
value_serde!(
    ParameterSepaueberweisungAufEinEmpfaengerkontoV1,
    Group,
    group
);
record!(ParameterSortenUndReisescheckbestellungV1,
    gewuenschtes_ausfuehrungsdatum_erlaubt: bool,
    minimale_vorlaufzeit: u64,
    maximale_vorlaufzeit: u64,
    bestellkonditionen_benoetigt: bool,
    erlaubte_bestellung: Vec<String>,
);
value_record!(ParameterSortenUndReisescheckbestellungV1, Group,
    gewuenschtes_ausfuehrungsdatum_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    minimale_vorlaufzeit: required(1) put scalar(num, num, 1, 4, &[]);
    maximale_vorlaufzeit: required(1) put scalar(num, num, 1, 4, &[]);
    bestellkonditionen_benoetigt: required(1) put scalar(jn, jn, 1, 1, &[]);
    erlaubte_bestellung: list(1, 0, 99) put scalar(an, an, 1, 20, &[]);
);
value_serde!(ParameterSortenUndReisescheckbestellungV1, Group, group);
record!(ParameterSortenUndReisescheckkonditionenV2,
    abrechnungswaehrung_landeswaehrung_erlaubt: bool,
    abrechnungswaehrung_euro_erlaubt: bool,
    produktart_sorten_reiseschecks: Vec<String>,
);
value_record!(ParameterSortenUndReisescheckkonditionenV2, Group,
    abrechnungswaehrung_landeswaehrung_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    abrechnungswaehrung_euro_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    produktart_sorten_reiseschecks: list(1, 1, 3) put scalar(an, an, 1, 1, &["1", "2", "3"]);
);
value_serde!(ParameterSortenUndReisescheckkonditionenV2, Group, group);
record!(ParameterTerminierteSepacor1sammellastschriftV1,
    maximale_anzahl_directdebittransfer_transactioninformation: u64,
    summenfeld_benoetigt: bool,
    einzelbuchung_erlaubt: bool,
    minimale_vorlaufzeit_fnal_rcur: u64,
    maximale_vorlaufzeit_fnal_rcur: u64,
    minimale_vorlaufzeit_frst_ooff: u64,
    maximale_vorlaufzeit_frst_ooff: u64,
    zulaessige_purpose_codes: Option<String>,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterTerminierteSepacor1sammellastschriftV1, Group,
    maximale_anzahl_directdebittransfer_transactioninformation: required(1) put scalar(num, num, 1, 7, &[]);
    summenfeld_benoetigt: required(1) put scalar(jn, jn, 1, 1, &[]);
    einzelbuchung_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    minimale_vorlaufzeit_fnal_rcur: required(1) put scalar(bounded, bounded, 1, 4, &[], 1..=u64::MAX);
    maximale_vorlaufzeit_fnal_rcur: required(1) put scalar(num, num, 1, 4, &[]);
    minimale_vorlaufzeit_frst_ooff: required(1) put scalar(bounded, bounded, 1, 4, &[], 1..=u64::MAX);
    maximale_vorlaufzeit_frst_ooff: required(1) put scalar(num, num, 1, 4, &[]);
    zulaessige_purpose_codes: optional(1) put scalar(an, an, 1, 4096, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 9) put scalar(an, an, 1, 256, &[]);
);
value_serde!(
    ParameterTerminierteSepacor1sammellastschriftV1,
    Group,
    group
);
record!(ParameterTerminierteSepaeinzellastschriftAendernV1,
    minimale_vorlaufzeit_fnal_rcur: u64,
    maximale_vorlaufzeit_fnal_rcur: u64,
    minimale_vorlaufzeit_frst_ooff: u64,
    maximale_vorlaufzeit_frst_ooff: u64,
);
value_record!(ParameterTerminierteSepaeinzellastschriftAendernV1, Group,
    minimale_vorlaufzeit_fnal_rcur: required(1) put scalar(bounded, bounded, 1, 4, &[], 1..=u64::MAX);
    maximale_vorlaufzeit_fnal_rcur: required(1) put scalar(num, num, 1, 4, &[]);
    minimale_vorlaufzeit_frst_ooff: required(1) put scalar(bounded, bounded, 1, 4, &[], 1..=u64::MAX);
    maximale_vorlaufzeit_frst_ooff: required(1) put scalar(num, num, 1, 4, &[]);
);
value_serde!(
    ParameterTerminierteSepaeinzellastschriftAendernV1,
    Group,
    group
);
record!(ParameterTerminierteSepaeinzellastschriftEinreichenV1,
    minimale_vorlaufzeit_fnal_rcur: u64,
    maximale_vorlaufzeit_fnal_rcur: u64,
    minimale_vorlaufzeit_frst_ooff: u64,
    maximale_vorlaufzeit_frst_ooff: u64,
);
value_record!(ParameterTerminierteSepaeinzellastschriftEinreichenV1, Group,
    minimale_vorlaufzeit_fnal_rcur: required(1) put scalar(bounded, bounded, 1, 4, &[], 1..=u64::MAX);
    maximale_vorlaufzeit_fnal_rcur: required(1) put scalar(num, num, 1, 4, &[]);
    minimale_vorlaufzeit_frst_ooff: required(1) put scalar(bounded, bounded, 1, 4, &[], 1..=u64::MAX);
    maximale_vorlaufzeit_frst_ooff: required(1) put scalar(num, num, 1, 4, &[]);
);
value_serde!(
    ParameterTerminierteSepaeinzellastschriftEinreichenV1,
    Group,
    group
);
record!(ParameterTerminierteSepafirmeneinzellastschriftAendernV1,
    minimale_vorlaufzeit_fnal_rcur: u64,
    maximale_vorlaufzeit_fnal_rcur: u64,
    minimale_vorlaufzeit_frst_ooff: u64,
    maximale_vorlaufzeit_frst_ooff: u64,
);
value_record!(ParameterTerminierteSepafirmeneinzellastschriftAendernV1, Group,
    minimale_vorlaufzeit_fnal_rcur: required(1) put scalar(bounded, bounded, 1, 4, &[], 1..=u64::MAX);
    maximale_vorlaufzeit_fnal_rcur: required(1) put scalar(num, num, 1, 4, &[]);
    minimale_vorlaufzeit_frst_ooff: required(1) put scalar(bounded, bounded, 1, 4, &[], 1..=u64::MAX);
    maximale_vorlaufzeit_frst_ooff: required(1) put scalar(num, num, 1, 4, &[]);
);
value_serde!(
    ParameterTerminierteSepafirmeneinzellastschriftAendernV1,
    Group,
    group
);
record!(ParameterTerminierteSepafirmeneinzellastschriftEinreichenV1,
    minimale_vorlaufzeit_fnal_rcur: u64,
    maximale_vorlaufzeit_fnal_rcur: u64,
    minimale_vorlaufzeit_frst_ooff: u64,
    maximale_vorlaufzeit_frst_ooff: u64,
);
value_record!(ParameterTerminierteSepafirmeneinzellastschriftEinreichenV1, Group,
    minimale_vorlaufzeit_fnal_rcur: required(1) put scalar(bounded, bounded, 1, 4, &[], 1..=u64::MAX);
    maximale_vorlaufzeit_fnal_rcur: required(1) put scalar(num, num, 1, 4, &[]);
    minimale_vorlaufzeit_frst_ooff: required(1) put scalar(bounded, bounded, 1, 4, &[], 1..=u64::MAX);
    maximale_vorlaufzeit_frst_ooff: required(1) put scalar(num, num, 1, 4, &[]);
);
value_serde!(
    ParameterTerminierteSepafirmeneinzellastschriftEinreichenV1,
    Group,
    group
);
record!(ParameterTerminierteSepafirmeneinzellastschriftEinreichenV2,
    minimale_vorlaufzeit_sepafirmenlastschrift: String,
    maximale_vorlaufzeit_sepafirmenlastschrift: String,
    zulaessige_purpose_codes: Option<String>,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterTerminierteSepafirmeneinzellastschriftEinreichenV2, Group,
    minimale_vorlaufzeit_sepafirmenlastschrift: required(1) put scalar(an, an, 1, 99, &[]);
    maximale_vorlaufzeit_sepafirmenlastschrift: required(1) put scalar(an, an, 1, 99, &[]);
    zulaessige_purpose_codes: optional(1) put scalar(an, an, 1, 4096, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 9) put scalar(an, an, 1, 256, &[]);
);
value_serde!(
    ParameterTerminierteSepafirmeneinzellastschriftEinreichenV2,
    Group,
    group
);
record!(ParameterTerminierteSepafirmensammellastschriftEinreichenV1,
    minimale_vorlaufzeit_fnal_rcur: u64,
    maximale_vorlaufzeit_fnal_rcur: u64,
    minimale_vorlaufzeit_frst_ooff: u64,
    maximale_vorlaufzeit_frst_ooff: u64,
    maximale_anzahl_directdebittransfer_transactioninformation: u64,
    summenfeld_benoetigt: bool,
    einzelbuchung_erlaubt: bool,
);
value_record!(ParameterTerminierteSepafirmensammellastschriftEinreichenV1, Group,
    minimale_vorlaufzeit_fnal_rcur: required(1) put scalar(bounded, bounded, 1, 4, &[], 1..=u64::MAX);
    maximale_vorlaufzeit_fnal_rcur: required(1) put scalar(num, num, 1, 4, &[]);
    minimale_vorlaufzeit_frst_ooff: required(1) put scalar(bounded, bounded, 1, 4, &[], 1..=u64::MAX);
    maximale_vorlaufzeit_frst_ooff: required(1) put scalar(num, num, 1, 4, &[]);
    maximale_anzahl_directdebittransfer_transactioninformation: required(1) put scalar(num, num, 1, 7, &[]);
    summenfeld_benoetigt: required(1) put scalar(jn, jn, 1, 1, &[]);
    einzelbuchung_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
);
value_serde!(
    ParameterTerminierteSepafirmensammellastschriftEinreichenV1,
    Group,
    group
);
record!(ParameterTerminierteSepafirmensammellastschriftEinreichenV2,
    minimale_vorlaufzeit_sepafirmenlastschrift: String,
    maximale_vorlaufzeit_sepafirmenlastschrift: String,
    maximale_anzahl_directdebittransfer_transactioninformation: u64,
    summenfeld_benoetigt: bool,
    einzelbuchung_erlaubt: bool,
    zulaessige_purpose_codes: Option<String>,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterTerminierteSepafirmensammellastschriftEinreichenV2, Group,
    minimale_vorlaufzeit_sepafirmenlastschrift: required(1) put scalar(an, an, 1, 99, &[]);
    maximale_vorlaufzeit_sepafirmenlastschrift: required(1) put scalar(an, an, 1, 99, &[]);
    maximale_anzahl_directdebittransfer_transactioninformation: required(1) put scalar(num, num, 1, 7, &[]);
    summenfeld_benoetigt: required(1) put scalar(jn, jn, 1, 1, &[]);
    einzelbuchung_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    zulaessige_purpose_codes: optional(1) put scalar(an, an, 1, 4096, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 9) put scalar(an, an, 1, 256, &[]);
);
value_serde!(
    ParameterTerminierteSepafirmensammellastschriftEinreichenV2,
    Group,
    group
);
record!(ParameterTerminierteSepainstantPaymentSammelzahlungV1,
    minimale_vorlaufzeit: u64,
    minimale_vorlaufzeit_minuten: Option<u64>,
    maximale_vorlaufzeit: u64,
    maximale_anzahl_credittransfertransactioninformation: u64,
    summenfeld_benoetigt: bool,
    zulaessige_purpose_codes: Option<String>,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterTerminierteSepainstantPaymentSammelzahlungV1, Group,
    minimale_vorlaufzeit: required(1) put scalar(num, num, 1, 4, &[]);
    minimale_vorlaufzeit_minuten: optional(1) put scalar(num, num, 1, 4, &[]);
    maximale_vorlaufzeit: required(1) put scalar(num, num, 1, 4, &[]);
    maximale_anzahl_credittransfertransactioninformation: required(1) put scalar(num, num, 1, 7, &[]);
    summenfeld_benoetigt: required(1) put scalar(jn, jn, 1, 1, &[]);
    zulaessige_purpose_codes: optional(1) put scalar(an, an, 1, 4096, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 9) put scalar(an, an, 1, 256, &[]);
);
value_serde!(
    ParameterTerminierteSepainstantPaymentSammelzahlungV1,
    Group,
    group
);
record!(ParameterTerminierteSepainstantPaymentSammelzahlungV2,
    minimale_vorlaufzeit: u64,
    minimale_vorlaufzeit_minuten: Option<u64>,
    maximale_vorlaufzeit: u64,
    maximale_anzahl_credittransfertransactioninformation: u64,
    summenfeld_benoetigt: bool,
    umwandlung_nach_sepaueberweisung_zulaessig_erlaubt: bool,
    zulaessige_purpose_codes: Option<String>,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterTerminierteSepainstantPaymentSammelzahlungV2, Group,
    minimale_vorlaufzeit: required(1) put scalar(num, num, 1, 4, &[]);
    minimale_vorlaufzeit_minuten: optional(1) put scalar(num, num, 1, 4, &[]);
    maximale_vorlaufzeit: required(1) put scalar(num, num, 1, 4, &[]);
    maximale_anzahl_credittransfertransactioninformation: required(1) put scalar(num, num, 1, 7, &[]);
    summenfeld_benoetigt: required(1) put scalar(jn, jn, 1, 1, &[]);
    umwandlung_nach_sepaueberweisung_zulaessig_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    zulaessige_purpose_codes: optional(1) put scalar(an, an, 1, 4096, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 9) put scalar(an, an, 1, 256, &[]);
);
value_serde!(
    ParameterTerminierteSepainstantPaymentSammelzahlungV2,
    Group,
    group
);
record!(ParameterTerminierteSepasammellastschriftEinreichenV1,
    minimale_vorlaufzeit_fnal_rcur: u64,
    maximale_vorlaufzeit_fnal_rcur: u64,
    minimale_vorlaufzeit_frst_ooff: u64,
    maximale_vorlaufzeit_frst_ooff: u64,
    maximale_anzahl_directdebittransfer_transactioninformation: u64,
    summenfeld_benoetigt: bool,
    einzelbuchung_erlaubt: bool,
);
value_record!(ParameterTerminierteSepasammellastschriftEinreichenV1, Group,
    minimale_vorlaufzeit_fnal_rcur: required(1) put scalar(bounded, bounded, 1, 4, &[], 1..=u64::MAX);
    maximale_vorlaufzeit_fnal_rcur: required(1) put scalar(num, num, 1, 4, &[]);
    minimale_vorlaufzeit_frst_ooff: required(1) put scalar(bounded, bounded, 1, 4, &[], 1..=u64::MAX);
    maximale_vorlaufzeit_frst_ooff: required(1) put scalar(num, num, 1, 4, &[]);
    maximale_anzahl_directdebittransfer_transactioninformation: required(1) put scalar(num, num, 1, 7, &[]);
    summenfeld_benoetigt: required(1) put scalar(jn, jn, 1, 1, &[]);
    einzelbuchung_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
);
value_serde!(
    ParameterTerminierteSepasammellastschriftEinreichenV1,
    Group,
    group
);
record!(ParameterTerminierteSepasammellastschriftEinreichenV2,
    minimale_vorlaufzeit_sepalastschrift: String,
    maximale_vorlaufzeit_sepalastschrift: String,
    maximale_anzahl_directdebittransfer_transactioninformation: u64,
    summenfeld_benoetigt: bool,
    einzelbuchung_erlaubt: bool,
    zulaessige_purpose_codes: Option<String>,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterTerminierteSepasammellastschriftEinreichenV2, Group,
    minimale_vorlaufzeit_sepalastschrift: required(1) put scalar(an, an, 1, 99, &[]);
    maximale_vorlaufzeit_sepalastschrift: required(1) put scalar(an, an, 1, 99, &[]);
    maximale_anzahl_directdebittransfer_transactioninformation: required(1) put scalar(num, num, 1, 7, &[]);
    summenfeld_benoetigt: required(1) put scalar(jn, jn, 1, 1, &[]);
    einzelbuchung_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    zulaessige_purpose_codes: optional(1) put scalar(an, an, 1, 4096, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 9) put scalar(an, an, 1, 256, &[]);
);
value_serde!(
    ParameterTerminierteSepasammellastschriftEinreichenV2,
    Group,
    group
);
record!(ParameterTerminierteSepasammelueberweisungEinreichenV1,
    minimale_vorlaufzeit: u64,
    maximale_vorlaufzeit: u64,
    maximale_anzahl_credittransfertransactioninformation: u64,
    summenfeld_benoetigt: bool,
    einzelbuchung_erlaubt: bool,
);
value_record!(ParameterTerminierteSepasammelueberweisungEinreichenV1, Group,
    minimale_vorlaufzeit: required(1) put scalar(bounded, bounded, 1, 4, &[], 1..=u64::MAX);
    maximale_vorlaufzeit: required(1) put scalar(num, num, 1, 4, &[]);
    maximale_anzahl_credittransfertransactioninformation: required(1) put scalar(num, num, 1, 7, &[]);
    summenfeld_benoetigt: required(1) put scalar(jn, jn, 1, 1, &[]);
    einzelbuchung_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
);
value_serde!(
    ParameterTerminierteSepasammelueberweisungEinreichenV1,
    Group,
    group
);
record!(ParameterTerminierterSepacor1einzellastschriftV1,
    minimale_vorlaufzeit_fnal_rcur: u64,
    maximale_vorlaufzeit_fnal_rcur: u64,
    minimale_vorlaufzeit_frst_ooff: u64,
    maximale_vorlaufzeit_frst_ooff: u64,
    zulaessige_purpose_codes: Option<String>,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterTerminierterSepacor1einzellastschriftV1, Group,
    minimale_vorlaufzeit_fnal_rcur: required(1) put scalar(bounded, bounded, 1, 4, &[], 1..=u64::MAX);
    maximale_vorlaufzeit_fnal_rcur: required(1) put scalar(num, num, 1, 4, &[]);
    minimale_vorlaufzeit_frst_ooff: required(1) put scalar(bounded, bounded, 1, 4, &[], 1..=u64::MAX);
    maximale_vorlaufzeit_frst_ooff: required(1) put scalar(num, num, 1, 4, &[]);
    zulaessige_purpose_codes: optional(1) put scalar(an, an, 1, 4096, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 9) put scalar(an, an, 1, 256, &[]);
);
value_serde!(
    ParameterTerminierterSepacor1einzellastschriftV1,
    Group,
    group
);
record!(ParameterTerminierterSepaeinzellastschriftEinreichenV2,
    minimale_vorlaufzeit_sepalastschrift: String,
    maximale_vorlaufzeit_sepalastschrift: String,
    zulaessige_purpose_codes: Option<String>,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterTerminierterSepaeinzellastschriftEinreichenV2, Group,
    minimale_vorlaufzeit_sepalastschrift: required(1) put scalar(an, an, 1, 99, &[]);
    maximale_vorlaufzeit_sepalastschrift: required(1) put scalar(an, an, 1, 99, &[]);
    zulaessige_purpose_codes: optional(1) put scalar(an, an, 1, 4096, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 9) put scalar(an, an, 1, 256, &[]);
);
value_serde!(
    ParameterTerminierterSepaeinzellastschriftEinreichenV2,
    Group,
    group
);
record!(ParameterUebersichtInstitutsverwalteterAuftraegeAnfordernV2,
    eingabe_anzahl_eintraege_erlaubt: bool,
    alle_konten_erlaubt: bool,
    unterstuetzte_sepadatenformate: Vec<String>,
);
value_record!(ParameterUebersichtInstitutsverwalteterAuftraegeAnfordernV2, Group,
    eingabe_anzahl_eintraege_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    alle_konten_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    unterstuetzte_sepadatenformate: list(1, 0, 9) put scalar(an, an, 1, 256, &[]);
);
value_serde!(
    ParameterUebersichtInstitutsverwalteterAuftraegeAnfordernV2,
    Group,
    group
);
record!(ParameterVordruckbestellungV1,
    formular: Vec<FormularV1>,
);
value_record!(ParameterVordruckbestellungV1, Group,
    formular: list(3, 1, 99) nested group(FormularV1);
);
value_serde!(ParameterVordruckbestellungV1, Group, group);
record!(ParameterWertpapierkurseV2,
    depot_erforderlich: bool,
    kursqualitaet_waehlbar: bool,
    zulaessige_boersenplaetze: Option<String>,
    kurspaket: Vec<String>,
);
value_record!(ParameterWertpapierkurseV2, Group,
    depot_erforderlich: required(1) put scalar(jn, jn, 1, 1, &[]);
    kursqualitaet_waehlbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    zulaessige_boersenplaetze: optional(1) put scalar(an, an, 1, 4096, &[]);
    kurspaket: list(1, 0, 99) put scalar(an, an, 1, 30, &[]);
);
value_serde!(ParameterWertpapierkurseV2, Group, group);
record!(ParameterWertpapierorderV3,
    region: String,
    wichtige_informationen_verpflichtend: bool,
    abweichendes_verrechnungskonto_erlaubt: String,
    verrechnungskonto_verpflichtend: bool,
    telefonnummer_verpflichtend: bool,
    zulaessige_boersenplaetze: Option<String>,
    gueltigkeitsdauer_xetra: Option<u64>,
    gueltigkeitsdauer_parkett: Option<String>,
    maximal_zulaessiger_auftragswert: Option<Amount>,
    zulaessige_limitarten: String,
    zulaessige_orderarten: Option<String>,
    zulaessige_zeitlimits: String,
);
value_record!(ParameterWertpapierorderV3, Group,
    region: required(1) put scalar(an, an, 1, 1, &["0", "1", "2"]);
    wichtige_informationen_verpflichtend: required(1) put scalar(jn, jn, 1, 1, &[]);
    abweichendes_verrechnungskonto_erlaubt: required(1) put scalar(an, an, 1, 1, &["0", "1", "2", "3", "4", "5", "6", "7", "8"]);
    verrechnungskonto_verpflichtend: required(1) put scalar(jn, jn, 1, 1, &[]);
    telefonnummer_verpflichtend: required(1) put scalar(jn, jn, 1, 1, &[]);
    zulaessige_boersenplaetze: optional(1) put scalar(an, an, 1, 4096, &[]);
    gueltigkeitsdauer_xetra: optional(1) put scalar(num, num, 1, 3, &[]);
    gueltigkeitsdauer_parkett: optional(1) put scalar(an, an, 1, 1, &["1", "2", "3", "4", "5"]);
    maximal_zulaessiger_auftragswert: optional(2) nested group(Amount);
    zulaessige_limitarten: required(1) put scalar(an, an, 1, 99, &[]);
    zulaessige_orderarten: optional(1) put scalar(an, an, 1, 99, &[]);
    zulaessige_zeitlimits: required(1) put scalar(an, an, 1, 99, &[]);
);
value_serde!(ParameterWertpapierorderV3, Group, group);
record!(ParameterWertpapierorderV4,
    region: String,
    wichtige_informationen_verpflichtend: bool,
    abweichendes_verrechnungskonto_erlaubt: String,
    verrechnungskonto_verpflichtend: bool,
    telefonnummer_verpflichtend: bool,
    zulaessige_boersenplaetze: Option<String>,
    gueltigkeitsdauer_xetra: Option<u64>,
    gueltigkeitsdauer_parkett: Option<String>,
    maximal_zulaessiger_auftragswert: Option<Amount>,
    zulaessige_limitarten: String,
    zulaessige_orderarten: Option<String>,
    zulaessige_zeitlimits: String,
    eingabe_anzahl_eintraege_erlaubt: bool,
    base64_kodiert: bool,
);
value_record!(ParameterWertpapierorderV4, Group,
    region: required(1) put scalar(an, an, 1, 1, &["0", "1", "2"]);
    wichtige_informationen_verpflichtend: required(1) put scalar(jn, jn, 1, 1, &[]);
    abweichendes_verrechnungskonto_erlaubt: required(1) put scalar(an, an, 1, 1, &["0", "1", "2", "3", "4", "5", "6", "7", "8"]);
    verrechnungskonto_verpflichtend: required(1) put scalar(jn, jn, 1, 1, &[]);
    telefonnummer_verpflichtend: required(1) put scalar(jn, jn, 1, 1, &[]);
    zulaessige_boersenplaetze: optional(1) put scalar(an, an, 1, 4096, &[]);
    gueltigkeitsdauer_xetra: optional(1) put scalar(num, num, 1, 3, &[]);
    gueltigkeitsdauer_parkett: optional(1) put scalar(an, an, 1, 1, &["1", "2", "3", "4", "5"]);
    maximal_zulaessiger_auftragswert: optional(2) nested group(Amount);
    zulaessige_limitarten: required(1) put scalar(an, an, 1, 99, &[]);
    zulaessige_orderarten: optional(1) put scalar(an, an, 1, 99, &[]);
    zulaessige_zeitlimits: required(1) put scalar(an, an, 1, 99, &[]);
    eingabe_anzahl_eintraege_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    base64_kodiert: required(1) put scalar(jn, jn, 1, 1, &[]);
);
value_serde!(ParameterWertpapierorderV4, Group, group);
record!(ParameterWertpapierorderaenderungV3,
    art_des_limits_aenderbar: bool,
    zulaessige_limitarten: Option<String>,
    preislimit_aenderbar: bool,
    art_des_zeitlimits_aenderbar: bool,
    zulaessige_zeitlimits: Option<String>,
    zeitlimit_aenderbar: bool,
    verrechnungskonto_aenderbar: String,
    telefonnummer_verpflichtend: bool,
    nominale_aenderbar: bool,
    wichtige_informationen_verpflichtend: bool,
    maximal_zulaessiger_auftragswert: Option<Amount>,
);
value_record!(ParameterWertpapierorderaenderungV3, Group,
    art_des_limits_aenderbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    zulaessige_limitarten: optional(1) put scalar(an, an, 1, 99, &[]);
    preislimit_aenderbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    art_des_zeitlimits_aenderbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    zulaessige_zeitlimits: optional(1) put scalar(an, an, 1, 99, &[]);
    zeitlimit_aenderbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    verrechnungskonto_aenderbar: required(1) put scalar(an, an, 1, 1, &["0", "1", "2"]);
    telefonnummer_verpflichtend: required(1) put scalar(jn, jn, 1, 1, &[]);
    nominale_aenderbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    wichtige_informationen_verpflichtend: required(1) put scalar(jn, jn, 1, 1, &[]);
    maximal_zulaessiger_auftragswert: optional(2) nested group(Amount);
);
value_serde!(ParameterWertpapierorderaenderungV3, Group, group);
record!(ParameterWertpapierorderaenderungV4,
    art_des_limits_aenderbar: bool,
    zulaessige_limitarten: Option<String>,
    preislimit_aenderbar: bool,
    stopplimit_aenderbar: bool,
    zweites_preislimit_aenderbar: bool,
    trailingabstand_aenderbar: bool,
    art_des_zeitlimits_aenderbar: bool,
    zulaessige_zeitlimits: Option<String>,
    zeitlimit_aenderbar: bool,
    verrechnungskonto_aenderbar: String,
    telefonnummer_verpflichtend: bool,
    nominale_aenderbar: bool,
    wichtige_informationen_verpflichtend: bool,
    maximal_zulaessiger_auftragswert: Option<Amount>,
);
value_record!(ParameterWertpapierorderaenderungV4, Group,
    art_des_limits_aenderbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    zulaessige_limitarten: optional(1) put scalar(an, an, 1, 99, &[]);
    preislimit_aenderbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    stopplimit_aenderbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    zweites_preislimit_aenderbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    trailingabstand_aenderbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    art_des_zeitlimits_aenderbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    zulaessige_zeitlimits: optional(1) put scalar(an, an, 1, 99, &[]);
    zeitlimit_aenderbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    verrechnungskonto_aenderbar: required(1) put scalar(an, an, 1, 1, &["0", "1", "2"]);
    telefonnummer_verpflichtend: required(1) put scalar(jn, jn, 1, 1, &[]);
    nominale_aenderbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    wichtige_informationen_verpflichtend: required(1) put scalar(jn, jn, 1, 1, &[]);
    maximal_zulaessiger_auftragswert: optional(2) nested group(Amount);
);
value_serde!(ParameterWertpapierorderaenderungV4, Group, group);
record!(ParameterWertpapierreferenznummernV2,
    suchbegriff_erlaubt: bool,
    region_erlaubt: bool,
    standardangebot_erlaubt: bool,
    neuemissionen_erlaubt: bool,
    zulaessige_boersenplaetze: Option<String>,
    zulaessige_wertpapiergruppe: Vec<String>,
);
value_record!(ParameterWertpapierreferenznummernV2, Group,
    suchbegriff_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    region_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    standardangebot_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    neuemissionen_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    zulaessige_boersenplaetze: optional(1) put scalar(an, an, 1, 4096, &[]);
    zulaessige_wertpapiergruppe: list(1, 0, 99) put scalar(an, an, 1, 35, &[]);
);
value_serde!(ParameterWertpapierreferenznummernV2, Group, group);
record!(ParameterWertpapierstammdatenV1,
    depot_erforderlich: bool,
    risikoklasse_des_wertpapiers_bedeutung: Vec<String>,
);
value_record!(ParameterWertpapierstammdatenV1, Group,
    depot_erforderlich: required(1) put scalar(jn, jn, 1, 1, &[]);
    risikoklasse_des_wertpapiers_bedeutung: list(1, 1, 99) put scalar(an, an, 1, 38, &[]);
);
value_serde!(ParameterWertpapierstammdatenV1, Group, group);
record!(ParameterWichtigeInformationenV2,
    auftragsidentifikation_erlaubt: bool,
    ordernummer_erlaubt: bool,
    zulaessige_kategorien: Vec<String>,
);
value_record!(ParameterWichtigeInformationenV2, Group,
    auftragsidentifikation_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    ordernummer_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    zulaessige_kategorien: list(1, 1, 99) put scalar(an, an, 1, 30, &[]);
);
value_serde!(ParameterWichtigeInformationenV2, Group, group);
record!(ParameterZahlungsverkehrsdateiFreigebenV1,
    maximale_vorlaufzeit: u64,
);
value_record!(ParameterZahlungsverkehrsdateiFreigebenV1, Group,
    maximale_vorlaufzeit: required(1) put scalar(num, num, 1, 4, &[]);
);
value_serde!(ParameterZahlungsverkehrsdateiFreigebenV1, Group, group);
record!(PersonendatenV2,
    anrede: Option<String>,
    titel: Option<String>,
    vorname: Option<String>,
    name: String,
    geburtsdatum: Option<Date>,
    geburtsname: Option<String>,
    familienstand: String,
);
value_record!(PersonendatenV2, Group,
    anrede: optional(1) put scalar(an, an, 1, 1, &["0", "1", "2", "3", "4", "5", "6"]);
    titel: optional(1) put scalar(an, an, 1, 30, &[]);
    vorname: optional(1) put scalar(an, an, 1, 30, &[]);
    name: required(1) put scalar(an, an, 1, 30, &[]);
    geburtsdatum: optional(1) put scalar(dat, dat, 8, 8, &[]);
    geburtsname: optional(1) put scalar(an, an, 1, 30, &[]);
    familienstand: required(1) put scalar(an, an, 1, 1, &["1", "2", "3", "4"]);
);
value_serde!(PersonendatenV2, Group, group);
record!(PositiverBetragV1,
    wert: Decimal,
    waehrung: CurrencyCode,
);
value_record!(PositiverBetragV1, Group,
    wert: required(1) put scalar(positive, positive, 1, 15, &[]);
    waehrung: required(1) put scalar(parsed, an.as_str, 3, 3, &[]);
);
value_serde!(PositiverBetragV1, Group, group);
record!(ProlongationV2,
    prolongationslaufzeit: u64,
    anlagebetrag_neu: Amount,
    wiederanlagekennzeichen_bei_prolongation: MaturityInstruction,
);
value_record!(ProlongationV2, Group,
    prolongationslaufzeit: required(1) put scalar(num, num, 1, 3, &[]);
    anlagebetrag_neu: required(2) nested group(Amount);
    wiederanlagekennzeichen_bei_prolongation: required(1) put scalar(parsed, an.as_str, 1, 1, &["1", "2"]);
);
value_serde!(ProlongationV2, Group, group);
record!(ProvidermerkmaleV1,
    mobilfunkprovider: u64,
    name_mobilfunkprovider: String,
    kartenbezeichnung_produktname: String,
    freie_betragswahl_erlaubt: bool,
    minimaler_ladebetrag_prepaid: Option<u64>,
    maximaler_ladebetrag_prepaid: Option<u64>,
    moegliche_ladebetraege: Option<String>,
);
value_record!(ProvidermerkmaleV1, Group,
    mobilfunkprovider: required(1) put scalar(num, num, 1, 2, &[]);
    name_mobilfunkprovider: required(1) put scalar(an, an, 1, 35, &[]);
    kartenbezeichnung_produktname: required(1) put scalar(an, an, 1, 35, &[]);
    freie_betragswahl_erlaubt: required(1) put scalar(jn, jn, 1, 1, &[]);
    minimaler_ladebetrag_prepaid: optional(1) put scalar(num, num, 1, 3, &[]);
    maximaler_ladebetrag_prepaid: optional(1) put scalar(num, num, 1, 3, &[]);
    moegliche_ladebetraege: optional(1) put scalar(an, an, 1, 99, &[]);
);
value_serde!(ProvidermerkmaleV1, Group, group);
record!(ReferenzAufWichtigeInformationenV2,
    art_der_wichtigen_informationen: String,
    kategorie_der_wichtigen_informationen: Option<String>,
    datum: Date,
    versionsnummer: u64,
);
value_record!(ReferenzAufWichtigeInformationenV2, Group,
    art_der_wichtigen_informationen: required(1) put scalar(an, an, 1, 1, &["1", "2"]);
    kategorie_der_wichtigen_informationen: optional(1) put scalar(an, an, 1, 30, &[]);
    datum: required(1) put scalar(dat, dat, 8, 8, &[]);
    versionsnummer: required(1) put scalar(num, num, 1, 3, &[]);
);
value_serde!(ReferenzAufWichtigeInformationenV2, Group, group);
record!(SepadauereinzellastschriftdetailsV1,
    erstmals_ausfuehren_am: VirtualDate,
    zeiteinheit: ScheduleUnit,
    turnus: u64,
    ausfuehrungstag: u64,
    letztmals_ausfuehren_am: Option<VirtualDate>,
);
value_record!(SepadauereinzellastschriftdetailsV1, Group,
    erstmals_ausfuehren_am: required(1) put scalar(vdat, vdat, 8, 8, &[]);
    zeiteinheit: required(1) put scalar(parsed, an.as_str, 1, 1, &["M", "W"]);
    turnus: required(1) put scalar(bounded, bounded, 1, 2, &[], 1..=u64::MAX);
    ausfuehrungstag: required(1) put scalar(bounded, bounded, 1, 2, &[], 1..=u64::MAX);
    letztmals_ausfuehren_am: optional(1) put scalar(vdat, vdat, 8, 8, &[]);
);
value_serde!(SepadauereinzellastschriftdetailsV1, Group, group);
record!(StammdatenAktienV2,
    heimatboerse: Option<String>,
    nennwert_wert: Option<Decimal>,
    kapitalveraenderungen: Option<String>,
    nominalwert_der_kapitalveraenderung: Option<Decimal>,
    dividende: Option<Decimal>,
    hvtermin: Option<Date>,
);
value_record!(StammdatenAktienV2, Group,
    heimatboerse: optional(1) put scalar(an, an, 4, 4, &[]);
    nennwert_wert: optional(1) put scalar(parsed, wrt, 1, 15, &[]);
    kapitalveraenderungen: optional(1) put scalar(an, an, 1, 1, &["1", "2"]);
    nominalwert_der_kapitalveraenderung: optional(1) put scalar(parsed, wrt, 1, 15, &[]);
    dividende: optional(1) put scalar(parsed, wrt, 1, 15, &[]);
    hvtermin: optional(1) put scalar(dat, dat, 8, 8, &[]);
);
value_serde!(StammdatenAktienV2, Group, group);
record!(StammdatenFondsV1,
    faelligkeit: Option<Date>,
    wiederanlagerabatt_von: Option<Date>,
    wiederanlagerabatt_bis: Option<Date>,
    wiederanlagerabatt_hoehe: Option<Decimal>,
    ausgabeaufschlag: Option<Decimal>,
    verwaltungsgebuehr: Option<Decimal>,
    depotbankgebuehr: Option<Decimal>,
    bemerkungen: Option<String>,
);
value_record!(StammdatenFondsV1, Group,
    faelligkeit: optional(1) put scalar(dat, dat, 8, 8, &[]);
    wiederanlagerabatt_von: optional(1) put scalar(dat, dat, 8, 8, &[]);
    wiederanlagerabatt_bis: optional(1) put scalar(dat, dat, 8, 8, &[]);
    wiederanlagerabatt_hoehe: optional(1) put scalar(parsed, wrt, 1, 15, &[]);
    ausgabeaufschlag: optional(1) put scalar(parsed, wrt, 1, 15, &[]);
    verwaltungsgebuehr: optional(1) put scalar(parsed, wrt, 1, 15, &[]);
    depotbankgebuehr: optional(1) put scalar(parsed, wrt, 1, 15, &[]);
    bemerkungen: optional(1) put scalar(txt, txt, 1, 2048, &[]);
);
value_serde!(StammdatenFondsV1, Group, group);
record!(StammdatenFondsV2,
    faelligkeit: Option<Date>,
    wiederanlagerabatt_von: Option<Date>,
    wiederanlagerabatt_bis: Option<Date>,
    wiederanlagerabatt_hoehe: Option<Decimal>,
    ausgabeaufschlag: Option<Decimal>,
    verwaltungsgebuehr: Option<Decimal>,
    depotbankgebuehr: Option<Decimal>,
    bemerkungen: Option<String>,
    link_verkaufsunterlagen: Option<String>,
);
value_record!(StammdatenFondsV2, Group,
    faelligkeit: optional(1) put scalar(dat, dat, 8, 8, &[]);
    wiederanlagerabatt_von: optional(1) put scalar(dat, dat, 8, 8, &[]);
    wiederanlagerabatt_bis: optional(1) put scalar(dat, dat, 8, 8, &[]);
    wiederanlagerabatt_hoehe: optional(1) put scalar(parsed, wrt, 1, 15, &[]);
    ausgabeaufschlag: optional(1) put scalar(parsed, wrt, 1, 15, &[]);
    verwaltungsgebuehr: optional(1) put scalar(parsed, wrt, 1, 15, &[]);
    depotbankgebuehr: optional(1) put scalar(parsed, wrt, 1, 15, &[]);
    bemerkungen: optional(1) put scalar(txt, txt, 1, 2048, &[]);
    link_verkaufsunterlagen: optional(1) put scalar(txt, txt, 1, 2048, &[]);
);
value_serde!(StammdatenFondsV2, Group, group);
record!(StammdatenOptionsscheineV1,
    heimatboerse: Option<String>,
    faelligkeit: Option<Date>,
    underlying: Option<String>,
    bezugsverhaeltnis: Option<String>,
);
value_record!(StammdatenOptionsscheineV1, Group,
    heimatboerse: optional(1) put scalar(an, an, 4, 4, &[]);
    faelligkeit: optional(1) put scalar(dat, dat, 8, 8, &[]);
    underlying: optional(1) put scalar(an, an, 1, 35, &[]);
    bezugsverhaeltnis: optional(1) put scalar(an, an, 1, 35, &[]);
);
value_serde!(StammdatenOptionsscheineV1, Group, group);
record!(StammdatenRentenV2,
    heimatboerse: Option<String>,
    nominalzinssatz: Option<Decimal>,
    emissionsdatum: Option<Date>,
    faelligkeit: Option<Date>,
    erster_zinstermin: Option<Date>,
    zinsperiode: Option<String>,
    einloesungskurs: Option<Decimal>,
    einloesungsart: Option<String>,
);
value_record!(StammdatenRentenV2, Group,
    heimatboerse: optional(1) put scalar(an, an, 4, 4, &[]);
    nominalzinssatz: optional(1) put scalar(parsed, wrt, 1, 15, &[]);
    emissionsdatum: optional(1) put scalar(dat, dat, 8, 8, &[]);
    faelligkeit: optional(1) put scalar(dat, dat, 8, 8, &[]);
    erster_zinstermin: optional(1) put scalar(dat, dat, 8, 8, &[]);
    zinsperiode: optional(1) put scalar(an, an, 1, 1, &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "A", "B", "C", "D", "E", "F"]);
    einloesungskurs: optional(1) put scalar(parsed, wrt, 1, 15, &[]);
    einloesungsart: optional(1) put scalar(an, an, 1, 1, &["1", "2", "3", "4", "6", "7", "8", "9", "A", "B", "C", "D", "E", "F", "G", "H", "J"]);
);
value_serde!(StammdatenRentenV2, Group, group);
record!(StueckelungsmoeglichkeitenV1,
    stueckelungsmoeglichkeit: Vec<String>,
);
value_record!(StueckelungsmoeglichkeitenV1, Group,
    stueckelungsmoeglichkeit: list(1, 1, 3) put scalar(an, an, 1, 1, &["1", "2", "3"]);
);
value_serde!(StueckelungsmoeglichkeitenV1, Group, group);
record!(TanmediumlisteV4,
    tanmediumklasse: String,
    status: String,
    kartennummer: Option<String>,
    kartenfolgenummer: Option<String>,
    kartenart: Option<u64>,
    kontoverbindung_auftraggeber: Option<NationalAccount>,
    gueltig_ab: Option<Date>,
    gueltig_bis: Option<Date>,
    tanlistennummer: Option<String>,
    bezeichnung_des_tanmediums: Option<String>,
    mobiltelefonnummer_verschleiert: Option<String>,
    mobiltelefonnummer: Option<String>,
    smsabbuchungskonto: Option<KontoverbindungInternationalV1>,
    anzahl_freie_tans: Option<u64>,
    letzte_benutzung: Option<Date>,
    freigeschaltet_am: Option<Date>,
);
value_record!(TanmediumlisteV4, Group,
    tanmediumklasse: required(1) put scalar(an, an, 1, 1, &["A", "G", "L", "M", "S"]);
    status: required(1) put scalar(an, an, 1, 1, &["1", "2", "3", "4"]);
    kartennummer: optional(1) put scalar(an, an, 1, 30, &[]);
    kartenfolgenummer: optional(1) put scalar(an, an, 1, 30, &[]);
    kartenart: optional(1) put scalar(num, num, 1, 2, &[]);
    kontoverbindung_auftraggeber: optional(4) nested group(NationalAccount);
    gueltig_ab: optional(1) put scalar(dat, dat, 8, 8, &[]);
    gueltig_bis: optional(1) put scalar(dat, dat, 8, 8, &[]);
    tanlistennummer: optional(1) put scalar(an, an, 1, 20, &[]);
    bezeichnung_des_tanmediums: optional(1) put scalar(an, an, 1, 32, &[]);
    mobiltelefonnummer_verschleiert: optional(1) put scalar(an, an, 1, 35, &[]);
    mobiltelefonnummer: optional(1) put scalar(an, an, 1, 35, &[]);
    smsabbuchungskonto: optional(6) nested group(KontoverbindungInternationalV1);
    anzahl_freie_tans: optional(1) put scalar(num, num, 1, 3, &[]);
    letzte_benutzung: optional(1) put scalar(dat, dat, 8, 8, &[]);
    freigeschaltet_am: optional(1) put scalar(dat, dat, 8, 8, &[]);
);
value_serde!(TanmediumlisteV4, Group, group);
record!(TelefonnummerV1,
    art_der_erreichbarkeit: Option<String>,
    anschlussart: Option<String>,
    telefon: String,
);
value_record!(TelefonnummerV1, Group,
    art_der_erreichbarkeit: optional(1) put scalar(an, an, 1, 1, &["1", "2", "9"]);
    anschlussart: optional(1) put scalar(an, an, 1, 1, &["1", "2"]);
    telefon: required(1) put scalar(an, an, 1, 35, &[]);
);
value_serde!(TelefonnummerV1, Group, group);
record!(TransaktionsinformationenFintskundenproduktV1,
    anzahl_transaktionen_gesamt: Option<u64>,
    anzahl_scatransaktionen: Option<u64>,
    datum_letzte_transaktion: Option<Date>,
    uhrzeit_letzte_transaktion: Option<Time>,
    datum_der_letzten_sca: Option<Date>,
    uhrzeit_der_letzten_sca: Option<Time>,
    bezugsmonat: Option<u64>,
    bezugsjahr: Option<u64>,
);
value_record!(TransaktionsinformationenFintskundenproduktV1, Group,
    anzahl_transaktionen_gesamt: optional(1) put scalar(num, num, 1, 16, &[]);
    anzahl_scatransaktionen: optional(1) put scalar(num, num, 1, 16, &[]);
    datum_letzte_transaktion: optional(1) put scalar(dat, dat, 8, 8, &[]);
    uhrzeit_letzte_transaktion: optional(1) put scalar(tim, tim, 6, 6, &[]);
    datum_der_letzten_sca: optional(1) put scalar(dat, dat, 8, 8, &[]);
    uhrzeit_der_letzten_sca: optional(1) put scalar(tim, tim, 6, 6, &[]);
    bezugsmonat: optional(1) put scalar(num, num, 1, 2, &[]);
    bezugsjahr: optional(1) put scalar(num, num, 4, 4, &[]);
);
value_serde!(TransaktionsinformationenFintskundenproduktV1, Group, group);
record!(TransaktionsinformationenV1,
    anzahl_transaktionen_gesamt: Option<u64>,
    anzahl_unbedienter_transaktionen: Option<u64>,
    anzahl_scatransaktionen: Option<u64>,
    anzahl_transaktionen_durch_nicht_registrierte_produkte: Option<u64>,
    datum_letzte_transaktion: Option<Date>,
    uhrzeit_letzte_transaktion: Option<Time>,
    datum_der_letzten_sca: Option<Date>,
    uhrzeit_der_letzten_sca: Option<Time>,
);
value_record!(TransaktionsinformationenV1, Group,
    anzahl_transaktionen_gesamt: optional(1) put scalar(num, num, 1, 16, &[]);
    anzahl_unbedienter_transaktionen: optional(1) put scalar(num, num, 1, 16, &[]);
    anzahl_scatransaktionen: optional(1) put scalar(num, num, 1, 16, &[]);
    anzahl_transaktionen_durch_nicht_registrierte_produkte: optional(1) put scalar(num, num, 1, 16, &[]);
    datum_letzte_transaktion: optional(1) put scalar(dat, dat, 8, 8, &[]);
    uhrzeit_letzte_transaktion: optional(1) put scalar(tim, tim, 6, 6, &[]);
    datum_der_letzten_sca: optional(1) put scalar(dat, dat, 8, 8, &[]);
    uhrzeit_der_letzten_sca: optional(1) put scalar(tim, tim, 6, 6, &[]);
);
value_serde!(TransaktionsinformationenV1, Group, group);
record!(UnterstuetzePaymentStatusReportsV1,
    payment_status_report_descriptor: Vec<String>,
);
value_record!(UnterstuetzePaymentStatusReportsV1, Group,
    payment_status_report_descriptor: list(1, 1, 99) put scalar(an, an, 1, 256, &[]);
);
value_serde!(UnterstuetzePaymentStatusReportsV1, Group, group);
record!(UnterstuetzteCamtmessagesV1,
    camtdescriptor: Vec<String>,
);
value_record!(UnterstuetzteCamtmessagesV1, Group,
    camtdescriptor: list(1, 1, 99) put scalar(an, an, 1, 256, &[]);
);
value_serde!(UnterstuetzteCamtmessagesV1, Group, group);
record!(UnterstuetzteSepaPainMessagesV1,
    sepa_descriptor: Vec<String>,
);
value_record!(UnterstuetzteSepaPainMessagesV1, Group,
    sepa_descriptor: list(1, 1, 99) put scalar(an, an, 1, 256, &[]);
);
value_serde!(UnterstuetzteSepaPainMessagesV1, Group, group);
record!(VerfuegungsberechtigteV2,
    name_1: String,
    name_2: Option<String>,
    verfuegungsberechtigter: Option<String>,
    verfuegungsberechtigung: Option<String>,
    verfuegungsbetrag: Option<Amount>,
    risikoklasse_des_benutzers: Option<String>,
);
value_record!(VerfuegungsberechtigteV2, Group,
    name_1: required(1) put scalar(an, an, 1, 35, &[]);
    name_2: optional(1) put scalar(an, an, 1, 35, &[]);
    verfuegungsberechtigter: optional(1) put scalar(an, an, 1, 1, &["1", "2", "3"]);
    verfuegungsberechtigung: optional(1) put scalar(an, an, 1, 1, &["0", "1", "2", "3"]);
    verfuegungsbetrag: optional(2) nested group(Amount);
    risikoklasse_des_benutzers: optional(1) put scalar(an, an, 1, 2, &[]);
);
value_serde!(VerfuegungsberechtigteV2, Group, group);
record!(VersionDerKonditionenV1,
    konditionenversion: String,
    datum_der_uebermittlung: Date,
    uhrzeit_der_uebermittlung: Time,
);
value_record!(VersionDerKonditionenV1, Group,
    konditionenversion: required(1) put scalar(an, an, 1, 10, &[]);
    datum_der_uebermittlung: required(1) put scalar(dat, dat, 8, 8, &[]);
    uhrzeit_der_uebermittlung: required(1) put scalar(tim, tim, 6, 6, &[]);
);
value_serde!(VersionDerKonditionenV1, Group, group);
record!(WertpapiergruppenV1,
    wertpapiergruppe_text: Vec<String>,
);
value_record!(WertpapiergruppenV1, Group,
    wertpapiergruppe_text: list(1, 0, 99) put scalar(an, an, 1, 35, &[]);
);
value_serde!(WertpapiergruppenV1, Group, group);
record!(WertpapierreferenzV2,
    referenzart: String,
    wertpapiercode: String,
);
value_record!(WertpapierreferenzV2, Group,
    referenzart: required(1) put scalar(an, an, 1, 1, &["1", "2", "3", "4"]);
    wertpapiercode: required(1) put scalar(an, an, 1, 30, &[]);
);
value_serde!(WertpapierreferenzV2, Group, group);
record!(WichtigeInformationenV2,
    art_der_wichtigen_informationen: String,
    kategorie_der_wichtigen_informationen: Option<String>,
    datum: Date,
    versionsnummer: u64,
    wertpapierhinweis: String,
);
value_record!(WichtigeInformationenV2, Group,
    art_der_wichtigen_informationen: required(1) put scalar(an, an, 1, 1, &["1", "2"]);
    kategorie_der_wichtigen_informationen: optional(1) put scalar(an, an, 1, 30, &[]);
    datum: required(1) put scalar(dat, dat, 8, 8, &[]);
    versionsnummer: required(1) put scalar(num, num, 1, 3, &[]);
    wertpapierhinweis: required(1) put scalar(txt, txt, 1, 2048, &[]);
);
value_serde!(WichtigeInformationenV2, Group, group);
record!(ZeitstempelV1,
    datum: Date,
    uhrzeit: Option<Time>,
);
value_record!(ZeitstempelV1, Group,
    datum: required(1) put scalar(dat, dat, 8, 8, &[]);
    uhrzeit: optional(1) put scalar(tim, tim, 6, 6, &[]);
);
value_serde!(ZeitstempelV1, Group, group);
record!(ZielmarktdatenV1,
    datensatz_zielmarkt: Vec<DatensatzZielmarktV1>,
);
value_record!(ZielmarktdatenV1, Group,
    datensatz_zielmarkt: list(3, 1, 30) nested group(DatensatzZielmarktV1);
);
value_serde!(ZielmarktdatenV1, Group, group);
payload!(hi::Hiaoms2, "HIAOMS", 2, true);
payload!(hi::Hiape1, "HIAPE", 1, true);
payload!(hi::Hiapn1, "HIAPN", 1, true);
payload!(hi::Hiaubs6, "HIAUBS", 6, true);
payload!(hi::Hiaubs7, "HIAUBS", 7, true);
payload!(hi::Hiaubs8, "HIAUBS", 8, true);
payload!(hi::Hiaubs9, "HIAUBS", 9, true);
payload!(hi::Hiazk2, "HIAZK", 2, true);
payload!(hi::Hibbs1, "HIBBS", 1, true);
payload!(hi::Hibbs2, "HIBBS", 2, true);
payload!(hi::Hibbss2, "HIBBSS", 2, true);
payload!(hi::Hibmb1, "HIBMB", 1, true);
payload!(hi::Hibmes1, "HIBMES", 1, true);
payload!(hi::Hibmes2, "HIBMES", 2, true);
payload!(hi::Hibsas1, "HIBSAS", 1, true);
payload!(hi::Hibses1, "HIBSES", 1, true);
payload!(hi::Hibses2, "HIBSES", 2, true);
payload!(hi::Hibsls1, "HIBSLS", 1, true);
payload!(hi::Hibvb1, "HIBVB", 1, true);
payload!(hi::Hibves1, "HIBVES", 1, true);
payload!(hi::Hibvp1, "HIBVP", 1, true);
payload!(hi::Hibvps1, "HIBVPS", 1, true);
payload!(hi::Hibvr1, "HIBVR", 1, true);
payload!(hi::Hibvrs1, "HIBVRS", 1, true);
value_record!(hi::Hibvs1, Segment,
    liste_epaymentreferenzkonten: optional(1) put group(ListeEpaymentreferenzkontenV1);
    auswahlliste_moeglicher_epaymentreferenzkonten: optional(1) put group(AuswahllisteMoeglicherEpaymentreferenzkontenV1);
    epaymentbenutzername: optional(1) put scalar(an, an, 1, 70, &[]);
    anrede: optional(1) put scalar(an, an, 1, 1, &["0", "1", "2", "3", "4", "5", "6"]);
    titel: optional(1) put scalar(an, an, 1, 30, &[]);
    vorname: optional(1) put scalar(an, an, 1, 30, &[]);
    name: optional(1) put scalar(an, an, 1, 30, &[]);
    geburtsdatum: optional(1) put scalar(dat, dat, 8, 8, &[]);
    lieferadresse: optional(1) put group(LieferadresseV1);
    liste_emailadressen: optional(1) put group(ListeEmailadressenV1);
    liste_telefonnummern: optional(1) put group(ListeTelefonnummernV1);
    epaymentvertrag_registrieren: optional(1) put scalar(jn, jn, 1, 1, &[]);
    epaymentvertrag_aendern: optional(1) put scalar(jn, jn, 1, 1, &[]);
    epaymentvertrag_sperren: optional(1) put scalar(jn, jn, 1, 1, &[]);
    epaymentvertrag_entsperren: optional(1) put scalar(jn, jn, 1, 1, &[]);
    epaymentvertrag_deregistrieren: optional(1) put scalar(jn, jn, 1, 1, &[]);
    epaymentstatus: optional(1) put scalar(an, an, 1, 64, &[]);
    sperre_bezahlfunktion: optional(1) put scalar(jn, jn, 1, 1, &[]);
    epayment_zwei_faktor_authentifizierung_immer_nutzen: optional(1) put scalar(jn, jn, 1, 1, &[]);
    zeitpunkt_der_anlage: optional(1) put scalar(dat, dat, 8, 8, &[]);
    datum_der_schliessung: optional(1) put scalar(dat, dat, 8, 8, &[]);
    offline_autorisierungslimit: optional(1) put scalar(parsed, wrt, 1, 15, &[]);
    epaymentpasswort: optional(1) put scalar(an, an, 1, 48, &[]);
    tanmediumliste: list(1, 0, 99) put group(TanmediumlisteV4);
);
value_serde!(hi::Hibvs1, Body, new);
payload!(hi::Hibvs1, "HIBVS", 1, true);
payload!(hi::Hibvss1, "HIBVSS", 1, true);
payload!(hi::Hicans7, "HICANS", 7, true);
payload!(hi::Hiccms1, "HICCMS", 1, true);
payload!(hi::Hicda1, "HICDA", 1, true);
payload!(hi::Hicdas1, "HICDAS", 1, true);
payload!(hi::Hicdb1, "HICDB", 1, true);
payload!(hi::Hicdbs1, "HICDBS", 1, true);
payload!(hi::Hicde1, "HICDE", 1, true);
payload!(hi::Hicdes1, "HICDES", 1, true);
payload!(hi::Hicdns1, "HICDNS", 1, true);
payload!(hi::Hicdus1, "HICDUS", 1, true);
payload!(hi::Hicmb1, "HICMB", 1, true);
payload!(hi::Hicmes1, "HICMES", 1, true);
payload!(hi::Hicmus1, "HICMUS", 1, true);
payload!(hi::Hicsb1, "HICSB", 1, true);
payload!(hi::Hicsb2, "HICSB", 2, true);
payload!(hi::Hicsbs2, "HICSBS", 2, true);
payload!(hi::Hicsus1, "HICSUS", 1, true);
payload!(hi::Hictas1, "HICTAS", 1, true);
value_record!(hi::Hictd1, Segment,
    kontoverbindung_international: required(1) put group(KontoverbindungInternationalV1);
    sepa_descriptor: required(1) put scalar(an, an, 1, 256, &[]);
    sepa_pain_message: required(1) put scalar(bin, bin, 0, usize::MAX, &[]);
    auftragsidentifikation: required(1) put scalar(an, an, 1, 99, &[]);
    informationen_zur_referenz: list(1, 1, usize::MAX) put group(InformationenZurReferenzV1);
);
value_serde!(hi::Hictd1, Body, new);
payload!(hi::Hictd1, "HICTD", 1, true);
payload!(hi::Hictds1, "HICTDS", 1, true);
value_record!(hi::Hicub1, Segment,
    kontoverbindung_international: required(1) put group(KontoverbindungInternationalV1);
    angaben_zu_empfaengerkonten: list(1, 1, usize::MAX) put group(AngabenZuEmpfaengerkontenV1);
);
value_serde!(hi::Hicub1, Body, new);
payload!(hi::Hicub1, "HICUB", 1, true);
payload!(hi::Hicums1, "HICUMS", 1, true);
payload!(hi::Hicvb1, "HICVB", 1, true);
payload!(hi::Hidbs1, "HIDBS", 1, true);
payload!(hi::Hidbs2, "HIDBS", 2, true);
payload!(hi::Hidbss2, "HIDBSS", 2, true);
payload!(hi::Hidda1, "HIDDA", 1, true);
payload!(hi::Hiddas1, "HIDDAS", 1, true);
payload!(hi::Hiddb1, "HIDDB", 1, true);
payload!(hi::Hiddbs1, "HIDDBS", 1, true);
payload!(hi::Hiddes1, "HIDDES", 1, true);
payload!(hi::Hiddls1, "HIDDLS", 1, true);
payload!(hi::Hiddns1, "HIDDNS", 1, true);
payload!(hi::Hiddus1, "HIDDUS", 1, true);
payload!(hi::Hidmb1, "HIDMB", 1, true);
payload!(hi::Hidmcs1, "HIDMCS", 1, true);
payload!(hi::Hidmes1, "HIDMES", 1, true);
payload!(hi::Hidmes2, "HIDMES", 2, true);
payload!(hi::Hidsas1, "HIDSAS", 1, true);
payload!(hi::Hidsb1, "HIDSB", 1, true);
payload!(hi::Hidscs1, "HIDSCS", 1, true);
payload!(hi::Hidses1, "HIDSES", 1, true);
payload!(hi::Hidses2, "HIDSES", 2, true);
payload!(hi::Hidsws1, "HIDSWS", 1, true);
payload!(hi::Hidvk2, "HIDVK", 2, true);
payload!(hi::Hidvks2, "HIDVKS", 2, true);
payload!(hi::Hieca1, "HIECA", 1, true);
payload!(hi::Hiecas1, "HIECAS", 1, true);
payload!(hi::Hieka3, "HIEKA", 3, true);
payload!(hi::Hieka4, "HIEKA", 4, true);
payload!(hi::Hieka5, "HIEKA", 5, true);
payload!(hi::Hieka6, "HIEKA", 6, true);
payload!(hi::Hiekas3, "HIEKAS", 3, true);
payload!(hi::Hiekas4, "HIEKAS", 4, true);
payload!(hi::Hiekas5, "HIEKAS", 5, true);
payload!(hi::Hiekas6, "HIEKAS", 6, true);
payload!(hi::Hiekb1, "HIEKB", 1, true);
payload!(hi::Hiekp1, "HIEKP", 1, true);
payload!(hi::Hiekp2, "HIEKP", 2, true);
payload!(hi::Hifda3, "HIFDA", 3, true);
payload!(hi::Hifdas3, "HIFDAS", 3, true);
payload!(hi::Hifdb3, "HIFDB", 3, true);
payload!(hi::Hifdl3, "HIFDL", 3, true);
payload!(hi::Hifds3, "HIFDS", 3, true);
payload!(hi::Hifdss3, "HIFDSS", 3, true);
payload!(hi::Hifga4, "HIFGA", 4, true);
payload!(hi::Hifgb4, "HIFGB", 4, true);
value_record!(hi::Hifgk3, Segment,
    version_der_konditionen: required(1) put group(VersionDerKonditionenV1);
    festgeldkondition: list(1, 1, 99) put group(FestgeldkonditionV3);
);
value_serde!(hi::Hifgk3, Body, new);
payload!(hi::Hifgk3, "HIFGK", 3, true);
payload!(hi::Hifgks3, "HIFGKS", 3, true);
payload!(hi::Hifgn4, "HIFGN", 4, true);
payload!(hi::Hifgns4, "HIFGNS", 4, true);
payload!(hi::Hifgp4, "HIFGP", 4, true);
payload!(hi::Hifpb1, "HIFPB", 1, true);
value_record!(hi::Hifpb2, Segment,
    produktname: required(1) put scalar(an, an, 1, 25, &[]);
    produktversion: required(1) put scalar(an, an, 1, 5, &[]);
    name_des_herstellers: required(1) put scalar(an, an, 1, 35, &[]);
    fintsproduktregistrierung_vorhanden: required(1) put scalar(jn, jn, 1, 1, &[]);
    fintsproduktregistrierungsnummer: optional(1) put scalar(an, an, 1, 25, &[]);
    transaktionsinformationen_fintskundenprodukt: list(1, 0, usize::MAX) put group(TransaktionsinformationenFintskundenproduktV1);
);
value_serde!(hi::Hifpb2, Body, new);
payload!(hi::Hifpb2, "HIFPB", 2, true);
payload!(hi::Hifpbs1, "HIFPBS", 1, true);
value_record!(hi::Hifpo2, Segment,
    erneutes_senden_erforderlich: required(1) put scalar(jn, jn, 1, 1, &[]);
    auftragsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer_splitting: optional(1) put scalar(an, an, 1, 99, &[]);
    wertpapierorderstatus: optional(1) put scalar(an, an, 1, 2, &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11"]);
    auftragsbezogene_informationen: optional(1) put scalar(txt, txt, 1, 2048, &[]);
    ausfuehrungsanzeige: optional(1) put scalar(bin, bin, 0, usize::MAX, &[]);
    wertpapierabrechnung: optional(1) put scalar(bin, bin, 0, usize::MAX, &[]);
    wichtige_informationen: list(1, 0, 99) put group(WichtigeInformationenV2);
);
value_serde!(hi::Hifpo2, Body, new);
payload!(hi::Hifpo2, "HIFPO", 2, true);
value_record!(hi::Hifpo3, Segment,
    erneutes_senden_erforderlich: required(1) put scalar(jn, jn, 1, 1, &[]);
    auftragsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer_splitting: optional(1) put scalar(an, an, 1, 99, &[]);
    wertpapierorderstatus: optional(1) put scalar(an, an, 1, 2, &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11"]);
    auftragsbezogene_informationen: optional(1) put scalar(txt, txt, 1, 2048, &[]);
    ausfuehrungsanzeige: optional(1) put scalar(bin, bin, 0, usize::MAX, &[]);
    wertpapierabrechnung: optional(1) put scalar(bin, bin, 0, usize::MAX, &[]);
    exante_offenlegung_pdf: optional(1) put scalar(bin, bin, 0, usize::MAX, &[]);
    zielmarktdaten: optional(1) put group(ZielmarktdatenV1);
    wichtige_informationen: list(1, 0, 99) put group(WichtigeInformationenV2);
);
value_serde!(hi::Hifpo3, Body, new);
payload!(hi::Hifpo3, "HIFPO", 3, true);
payload!(hi::Hifpos2, "HIFPOS", 2, true);
payload!(hi::Hifpos3, "HIFPOS", 3, true);
value_record!(hi::Hifra1, Segment,
    auftragsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    freistellungsbetrag: optional(1) put group(Amount);
    kontoverbindung: list(1, 0, usize::MAX) put group(NationalAccount);
);
value_serde!(hi::Hifra1, Body, new);
payload!(hi::Hifra1, "HIFRA", 1, true);
value_record!(hi::Hifrd2, Segment,
    kreditinstitutskennung: optional(1) put group(BankId);
    gueltig_ab: required(1) put scalar(dat, dat, 8, 8, &[]);
    gueltig_bis: required(1) put scalar(dat, dat, 8, 8, &[]);
    freistellungsbetrag: required(1) put group(Amount);
    restfreistellungsbetrag: optional(1) put group(Amount);
    einreichungsdatum: optional(1) put scalar(dat, dat, 8, 8, &[]);
    kontoverbindung: list(1, 0, 99) put group(NationalAccount);
);
value_serde!(hi::Hifrd2, Body, new);
payload!(hi::Hifrd2, "HIFRD", 2, true);
value_record!(hi::Hifrd3, Segment,
    kreditinstitutskennung: optional(1) put group(BankId);
    gueltig_ab: required(1) put scalar(dat, dat, 8, 8, &[]);
    gueltig_bis: optional(1) put scalar(dat, dat, 8, 8, &[]);
    freistellungsbetrag: required(1) put group(Amount);
    familienstand_freistellungsauftrag: optional(1) put scalar(an, an, 1, 1, &["1", "2", "3", "4", "5", "6"]);
    restfreistellungsbetrag: optional(1) put group(Amount);
    inanspruchnahme: optional(1) put group(Amount);
    einreichungsdatum: optional(1) put scalar(dat, dat, 8, 8, &[]);
    auftragsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    kontoverbindung: list(1, 0, usize::MAX) put group(NationalAccount);
);
value_serde!(hi::Hifrd3, Body, new);
payload!(hi::Hifrd3, "HIFRD", 3, true);
value_record!(hi::Hifrd4, Segment,
    kreditinstitutskennung: optional(1) put group(BankId);
    institutskennzeichen: optional(1) put scalar(num, num, 1, 2, &[]);
    kennzeichen_fsa_nv: required(1) put scalar(an, an, 1, 1, &["F", "N"]);
    gueltig_ab: required(1) put scalar(dat, dat, 8, 8, &[]);
    gueltig_bis: optional(1) put scalar(dat, dat, 8, 8, &[]);
    freistellungsbetrag: optional(1) put group(Amount);
    familienstand_freistellungsauftrag: optional(1) put scalar(an, an, 1, 1, &["1", "2", "3", "4", "5", "6"]);
    restfreistellungsbetrag: optional(1) put group(Amount);
    inanspruchnahme: optional(1) put group(Amount);
    ordnungsnummer_finanzamt: optional(1) put scalar(an, an, 1, 16, &[]);
    einreichungsdatum: optional(1) put scalar(dat, dat, 8, 8, &[]);
    auftragsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    kontoverbindung: list(1, 0, usize::MAX) put group(NationalAccount);
);
value_serde!(hi::Hifrd4, Body, new);
payload!(hi::Hifrd4, "HIFRD", 4, true);
payload!(hi::Hifrds3, "HIFRDS", 3, true);
payload!(hi::Hifrds4, "HIFRDS", 4, true);
payload!(hi::Higams4, "HIGAMS", 4, true);
value_record!(hi::Hiinf4, Segment,
    freitextinformationen: list(1, 0, 99) put group(FreitextinformationenV1);
);
value_serde!(hi::Hiinf4, Body, new);
payload!(hi::Hiinf4, "HIINF", 4, true);
payload!(hi::Hiipe1, "HIIPE", 1, true);
payload!(hi::Hiipe2, "HIIPE", 2, true);
payload!(hi::Hiipes1, "HIIPES", 1, true);
payload!(hi::Hiipes2, "HIIPES", 2, true);
payload!(hi::Hiipm1, "HIIPM", 1, true);
payload!(hi::Hiipm2, "HIIPM", 2, true);
payload!(hi::Hiipms1, "HIIPMS", 1, true);
payload!(hi::Hiipms2, "HIIPMS", 2, true);
payload!(hi::Hiips1, "HIIPS", 1, true);
payload!(hi::Hiipss1, "HIIPSS", 1, true);
payload!(hi::Hiipz1, "HIIPZ", 1, true);
payload!(hi::Hiipz2, "HIIPZ", 2, true);
payload!(hi::Hiipzs1, "HIIPZS", 1, true);
payload!(hi::Hiipzs2, "HIIPZS", 2, true);
payload!(hi::Hiiss1, "HIISS", 1, true);
payload!(hi::Hiisss1, "HIISSS", 1, true);
payload!(hi::Hikaa1, "HIKAA", 1, true);
payload!(hi::Hikaa2, "HIKAA", 2, true);
payload!(hi::Hikaas1, "HIKAAS", 1, true);
payload!(hi::Hikaas2, "HIKAAS", 2, true);
payload!(hi::Hikass2, "HIKASS", 2, true);
payload!(hi::Hikau1, "HIKAU", 1, true);
payload!(hi::Hikau2, "HIKAU", 2, true);
payload!(hi::Hikau3, "HIKAU", 3, true);
value_record!(hi::Hikdd1, Segment,
    kundenstammdatenart: optional(1) put scalar(an, an, 1, 1, &["1", "2", "3", "4", "5", "9"]);
    personendaten: optional(1) put group(PersonendatenV2);
    adressdaten: list(1, 0, usize::MAX) put group(AdressdatenV1);
);
value_serde!(hi::Hikdd1, Body, new);
payload!(hi::Hikdd1, "HIKDD", 1, true);
payload!(hi::Hikdms5, "HIKDMS", 5, true);
value_record!(hi::Hikia4, Segment,
    informationen: list(1, 0, 999) put group(InformationenV3);
);
value_serde!(hi::Hikia4, Body, new);
payload!(hi::Hikia4, "HIKIA", 4, true);
value_record!(hi::Hikif2, Segment,
    kontoverbindung: required(1) put group(NationalAccount);
    kontoart: required(1) put scalar(num, num, 1, 2, &[]);
    name_kontoinhaber_1: required(1) put scalar(an, an, 1, 35, &[]);
    name_kontoinhaber_2: optional(1) put scalar(an, an, 1, 35, &[]);
    kontoproduktbezeichnung: optional(1) put scalar(an, an, 1, 30, &[]);
    kontowaehrung: optional(1) put scalar(parsed, an.as_str, 3, 3, &[]);
    eroeffnungsdatum: optional(1) put scalar(dat, dat, 8, 8, &[]);
    sollzins: optional(1) put scalar(parsed, wrt, 1, 15, &[]);
    habenzins: optional(1) put scalar(parsed, wrt, 1, 15, &[]);
    ueberziehungszins: optional(1) put scalar(parsed, wrt, 1, 15, &[]);
    kreditlinie: optional(1) put group(Amount);
    referenzkonto: optional(1) put group(NationalAccount);
    briefanschrift: optional(1) put group(AdresseV2);
    versandart_kontoauszug: optional(1) put scalar(an, an, 1, 1, &["0", "1", "2", "3", "4"]);
    turnus_kontoauszug: optional(1) put scalar(an, an, 1, 1, &["1", "2", "3", "4", "5", "6"]);
    weitere_informationen: optional(1) put scalar(txt, txt, 1, 2048, &[]);
    verfuegungsberechtigte: list(1, 0, 9) put group(VerfuegungsberechtigteV2);
);
value_serde!(hi::Hikif2, Body, new);
payload!(hi::Hikif2, "HIKIF", 2, true);
value_record!(hi::Hikif3, Segment,
    kontoverbindung_international: required(1) put group(KontoverbindungInternationalV1);
    kontoart: required(1) put scalar(num, num, 1, 2, &[]);
    name_kontoinhaber_1: required(1) put scalar(an, an, 1, 35, &[]);
    name_kontoinhaber_2: optional(1) put scalar(an, an, 1, 35, &[]);
    kontoproduktbezeichnung: optional(1) put scalar(an, an, 1, 30, &[]);
    kontowaehrung: optional(1) put scalar(parsed, an.as_str, 3, 3, &[]);
    eroeffnungsdatum: optional(1) put scalar(dat, dat, 8, 8, &[]);
    sollzins: optional(1) put scalar(parsed, wrt, 1, 15, &[]);
    habenzins: optional(1) put scalar(parsed, wrt, 1, 15, &[]);
    ueberziehungszins: optional(1) put scalar(parsed, wrt, 1, 15, &[]);
    kreditlinie: optional(1) put group(Amount);
    referenzkonto: optional(1) put group(NationalAccount);
    briefanschrift: optional(1) put group(AdresseV2);
    versandart_kontoauszug: optional(1) put scalar(an, an, 1, 1, &["0", "1", "2", "3", "4"]);
    turnus_kontoauszug: optional(1) put scalar(an, an, 1, 1, &["1", "2", "3", "4", "5", "6"]);
    weitere_informationen: optional(1) put scalar(txt, txt, 1, 2048, &[]);
    verfuegungsberechtigte: list(1, 0, 9) put group(VerfuegungsberechtigteV2);
);
value_serde!(hi::Hikif3, Body, new);
payload!(hi::Hikif3, "HIKIF", 3, true);
value_record!(hi::Hinea2, Segment,
    wertpapierreferenz: optional(1) put group(WertpapierreferenzV2);
    wertpapierbezeichnung: optional(1) put scalar(an, an, 1, 99, &[]);
    emissionsstatus: optional(1) put scalar(an, an, 1, 1, &["1", "2", "3", "4"]);
    zeichnung_moeglich: required(1) put scalar(jn, jn, 1, 1, &[]);
    emissionswaehrung: optional(1) put scalar(parsed, an.as_str, 3, 3, &[]);
    zeichnungsverfahren: optional(1) put scalar(an, an, 1, 1, &["1", "2", "3"]);
    incentivemerkmal_zulaessig: required(1) put scalar(jn, jn, 1, 1, &[]);
    zeichnungserlaeuterung: optional(1) put scalar(txt, txt, 1, 200, &[]);
    branche: optional(1) put scalar(an, an, 1, 35, &[]);
    risikoklasse_des_wertpapiers: optional(1) put scalar(an, an, 1, 2, &[]);
    emissionspreis: optional(1) put group(Amount);
    emissionspreis_erlaeuterung: optional(1) put scalar(txt, txt, 1, 80, &[]);
    wertpapierart_text: optional(1) put scalar(an, an, 1, 99, &[]);
    zeichnungsfrist_von: optional(1) put group(ZeitstempelV1);
    zeichnungsfrist_bis: optional(1) put group(ZeitstempelV1);
    zeichnungsfrist_erlaeuterung: optional(1) put scalar(txt, txt, 1, 80, &[]);
    earlyorderfrist_bis: optional(1) put group(ZeitstempelV1);
    earlyorderfrist_bis_erlaeuterung: optional(1) put scalar(txt, txt, 1, 80, &[]);
    erster_handelstag: optional(1) put scalar(dat, dat, 8, 8, &[]);
    erster_handelstag_erlaeuterung: optional(1) put scalar(txt, txt, 1, 80, &[]);
    emissionsvolumen: optional(1) put scalar(an, an, 1, 50, &[]);
    greenshoe: optional(1) put scalar(an, an, 1, 50, &[]);
    einheit_der_effektennotiz: optional(1) put scalar(an, an, 1, 1, &["1", "2", "3", "4", "9"]);
    preisspanne_von: optional(1) put group(Amount);
    preisspanne_bis: optional(1) put group(Amount);
    preisspanne_erlaeuterung: optional(1) put scalar(txt, txt, 1, 80, &[]);
    mindestzeichnung_stueck: optional(1) put scalar(parsed, wrt, 1, 15, &[]);
    mindestzeichnung_betrag: optional(1) put group(Amount);
    zulaessige_limitschritte: optional(1) put scalar(parsed, wrt, 1, 15, &[]);
    konsortialfuehrer: optional(1) put scalar(txt, txt, 1, 200, &[]);
    angaben_zur_wertstellung: optional(1) put scalar(an, an, 1, 35, &[]);
    weitere_zeichnungsinformationen: optional(1) put scalar(txt, txt, 1, 2048, &[]);
    besondere_hinweise: optional(1) put scalar(txt, txt, 1, 200, &[]);
    weblink: optional(1) put scalar(an, an, 1, 256, &[]);
    boersenplatzinformation: list(1, 0, 99) put group(BoersenplatzinformationV3);
);
value_serde!(hi::Hinea2, Body, new);
payload!(hi::Hinea2, "HINEA", 2, true);
payload!(hi::Hineas2, "HINEAS", 2, true);
value_record!(hi::Hinez2, Segment,
    erneutes_senden_erforderlich: required(1) put scalar(jn, jn, 1, 1, &[]);
    auftragsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer_splitting: optional(1) put scalar(an, an, 1, 99, &[]);
    wertpapierorderstatus: optional(1) put scalar(an, an, 1, 2, &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11"]);
    auftragsbezogene_informationen: optional(1) put scalar(txt, txt, 1, 2048, &[]);
    wichtige_informationen: list(1, 0, 99) put group(WichtigeInformationenV2);
);
value_serde!(hi::Hinez2, Body, new);
payload!(hi::Hinez2, "HINEZ", 2, true);
value_record!(hi::Hinez3, Segment,
    erneutes_senden_erforderlich: required(1) put scalar(jn, jn, 1, 1, &[]);
    auftragsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer_splitting: optional(1) put scalar(an, an, 1, 99, &[]);
    wertpapierorderstatus: optional(1) put scalar(an, an, 1, 2, &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11"]);
    auftragsbezogene_informationen: optional(1) put scalar(txt, txt, 1, 2048, &[]);
    exante_offenlegung_pdf: optional(1) put scalar(bin, bin, 0, usize::MAX, &[]);
    zielmarktdaten: optional(1) put group(ZielmarktdatenV1);
    wichtige_informationen: list(1, 0, 99) put group(WichtigeInformationenV2);
);
value_serde!(hi::Hinez3, Body, new);
payload!(hi::Hinez3, "HINEZ", 3, true);
payload!(hi::Hinezs2, "HINEZS", 2, true);
payload!(hi::Hinezs3, "HINEZS", 3, true);
payload!(hi::Hioan2, "HIOAN", 2, true);
payload!(hi::Hioan3, "HIOAN", 3, true);
payload!(hi::Hioan4, "HIOAN", 4, true);
payload!(hi::Hipba1, "HIPBA", 1, true);
payload!(hi::Hipkb1, "HIPKB", 1, true);
payload!(hi::Hipkb2, "HIPKB", 2, true);
payload!(hi::Hipks1, "HIPKS", 1, true);
value_record!(hi::Hipna1, Segment,
    nachrichtentypinformation: list(1, 1, usize::MAX) put group(NachrichtentypinformationV1);
);
value_serde!(hi::Hipna1, Body, new);
payload!(hi::Hipna1, "HIPNA", 1, true);
value_record!(hi::Hipof1, Segment,
    dokumentid: required(1) put scalar(an, an, 1, 256, &[]);
    nachrichtentyp: optional(1) put scalar(an, an, 1, 3, &[]);
    betrefftext: required(1) put scalar(an, an, 1, 80, &[]);
    bereitstellungsdatum: required(1) put scalar(dat, dat, 8, 8, &[]);
    nachricht_abgerufen: required(1) put scalar(jn, jn, 1, 1, &[]);
    nachricht_abgerufen_am: optional(1) put scalar(dat, dat, 8, 8, &[]);
    quittierung: required(1) put scalar(parsed, an.as_str, 1, 1, &["0", "1", "2"]);
    quittierung_bis: optional(1) put scalar(dat, dat, 8, 8, &[]);
    quittierung_am: optional(1) put scalar(dat, dat, 8, 8, &[]);
    eka_kontoverbindung: optional(1) put group(KontoverbindungInternationalV1);
    aufbewahrungszeitraum: optional(1) put scalar(dat, dat, 8, 8, &[]);
    formatinformation: list(1, 0, 9) put group(FormatinformationV3);
);
value_serde!(hi::Hipof1, Body, new);
payload!(hi::Hipof1, "HIPOF", 1, true);
payload!(hi::Hipofs1, "HIPOFS", 1, true);
payload!(hi::Hipofs2, "HIPOFS", 2, true);
value_record!(hi::Hippb1, Segment,
    kontoverbindung_international: required(1) put group(KontoverbindungInternationalV1);
    mobilfunknummer: required(1) put scalar(an, an, 1, 35, &[]);
    ladebetrag_prepaid: required(1) put group(Amount);
    auftragsidentifikation: required(1) put scalar(an, an, 1, 99, &[]);
    dauerauftragdetails: required(1) put group(DauerauftragdetailsV3);
    auftrag_loeschbar: optional(1) put scalar(jn, jn, 1, 1, &[]);
    providermerkmale: list(1, 1, 99) put group(ProvidermerkmaleV1);
);
value_serde!(hi::Hippb1, Body, new);
payload!(hi::Hippb1, "HIPPB", 1, true);
payload!(hi::Hippbs1, "HIPPBS", 1, true);
payload!(hi::Hippds1, "HIPPDS", 1, true);
payload!(hi::Hippds2, "HIPPDS", 2, true);
payload!(hi::Hippes1, "HIPPES", 1, true);
payload!(hi::Hipvb1, "HIPVB", 1, true);
value_record!(hi::Hipvb2, Segment,
    tpp_name: required(1) put scalar(an, an, 1, 64, &[]);
    eidasregistrierung: required(1) put scalar(an, an, 1, 256, &[]);
    tpprolle: required(1) put scalar(parsed, an.as_str, 1, 2, &["1", "2", "3", "9"]);
    technische_kennung: optional(1) put scalar(an, an, 1, 99, &[]);
    informationen_pisp: optional(1) put group(InformationenPispV1);
    informationen_piisp: optional(1) put group(InformationenPiispV1);
    information_aisp: list(1, 0, usize::MAX) put group(InformationAispV1);
);
value_serde!(hi::Hipvb2, Body, new);
payload!(hi::Hipvb2, "HIPVB", 2, true);
payload!(hi::Hipvbs1, "HIPVBS", 1, true);
payload!(hi::Hipvbs2, "HIPVBS", 2, true);
payload!(hi::Hipvls1, "HIPVLS", 1, true);
payload!(hi::Hipwas1, "HIPWAS", 1, true);
payload!(hi::Hipwb1, "HIPWB", 1, true);
payload!(hi::Hipwb2, "HIPWB", 2, true);
payload!(hi::Hipwbs1, "HIPWBS", 1, true);
payload!(hi::Hipwbs2, "HIPWBS", 2, true);
payload!(hi::Hipwe1, "HIPWE", 1, true);
payload!(hi::Hipwe2, "HIPWE", 2, true);
payload!(hi::Hipwes1, "HIPWES", 1, true);
payload!(hi::Hipwls1, "HIPWLS", 1, true);
payload!(hi::Hisccs1, "HISCCS", 1, true);
value_record!(hi::Hispa1, Segment,
    sepakontoverbindung: list(1, 0, 999) put group(KontoverbindungZvInternationalV1);
);
value_serde!(hi::Hispa1, Body, new);
payload!(hi::Hispa1, "HISPA", 1, true);
payload!(hi::Hispas1, "HISPAS", 1, true);
payload!(hi::Hispas2, "HISPAS", 2, true);
payload!(hi::Hispas3, "HISPAS", 3, true);
payload!(hi::Hisrbs2, "HISRBS", 2, true);
value_record!(hi::Hisrk2, Segment,
    produktart_sorten_reiseschecks: required(1) put scalar(an, an, 1, 1, &["1", "2", "3"]);
    fremdwaehrung: required(1) put scalar(parsed, an.as_str, 3, 3, &[]);
    waehrungsbezeichnung: optional(1) put scalar(an, an, 1, 35, &[]);
    standardeinheit: required(1) put scalar(num, num, 1, 4, &["1", "100", "1000"]);
    kursnotierungsart: required(1) put scalar(an, an, 1, 1, &["1", "2"]);
    geldkurs: optional(1) put group(BoersenkursV1);
    briefkurs: required(1) put group(BoersenkursV1);
    erlaubte_stueckelungsart: optional(1) put scalar(an, an, 1, 1, &["1", "2", "3"]);
    kleinster_betrag: optional(1) put group(Amount);
    kleinster_schritt: optional(1) put group(Amount);
    art_des_einfuhrlimits: optional(1) put scalar(an, an, 1, 1, &["0", "1", "2", "3"]);
    einfuhrlimit: optional(1) put group(Amount);
    art_des_ausfuhrlimits: optional(1) put scalar(an, an, 1, 1, &["0", "1", "2", "3"]);
    ausfuhrlimit: optional(1) put group(Amount);
    seltene_waehrung: optional(1) put scalar(jn, jn, 1, 1, &[]);
    nennwerte: optional(1) put group(NennwerteV1);
    stueckelungsmoeglichkeiten: optional(1) put group(StueckelungsmoeglichkeitenV1);
    bestellkonditionen: list(1, 0, 99) put group(BestellkonditionenV2);
);
value_serde!(hi::Hisrk2, Body, new);
payload!(hi::Hisrk2, "HISRK", 2, true);
payload!(hi::Hisrks2, "HISRKS", 2, true);
payload!(hi::Hissr1, "HISSR", 1, true);
payload!(hi::Hissrs1, "HISSRS", 1, true);
payload!(hi::Hiszt1, "HISZT", 1, false);
payload!(hi::Hiutas2, "HIUTAS", 2, true);
payload!(hi::Hivdbs3, "HIVDBS", 3, true);
payload!(hi::Hiwdu5, "HIWDU", 5, true);
value_record!(hi::Hiwfo2, Segment,
    erneutes_senden_erforderlich: required(1) put scalar(jn, jn, 1, 1, &[]);
    auftragsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer_splitting: optional(1) put scalar(an, an, 1, 99, &[]);
    wertpapierorderstatus: optional(1) put scalar(an, an, 1, 2, &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11"]);
    auftragsbezogene_informationen: optional(1) put scalar(txt, txt, 1, 2048, &[]);
    wichtige_informationen: list(1, 0, 99) put group(WichtigeInformationenV2);
);
value_serde!(hi::Hiwfo2, Body, new);
payload!(hi::Hiwfo2, "HIWFO", 2, true);
value_record!(hi::Hiwfo3, Segment,
    erneutes_senden_erforderlich: required(1) put scalar(jn, jn, 1, 1, &[]);
    auftragsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer_splitting: optional(1) put scalar(an, an, 1, 99, &[]);
    wertpapierorderstatus: optional(1) put scalar(an, an, 1, 2, &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11"]);
    auftragsbezogene_informationen: optional(1) put scalar(txt, txt, 1, 2048, &[]);
    exante_offenlegung_pdf: optional(1) put scalar(bin, bin, 0, usize::MAX, &[]);
    zielmarktdaten: optional(1) put group(ZielmarktdatenV1);
    wichtige_informationen: list(1, 0, 99) put group(WichtigeInformationenV2);
);
value_serde!(hi::Hiwfo3, Body, new);
payload!(hi::Hiwfo3, "HIWFO", 3, true);
payload!(hi::Hiwfos2, "HIWFOS", 2, true);
payload!(hi::Hiwfos3, "HIWFOS", 3, true);
payload!(hi::Hiwfp3, "HIWFP", 3, true);
payload!(hi::Hiwfps3, "HIWFPS", 3, true);
value_record!(hi::Hiwoa3, Segment,
    erneutes_senden_erforderlich: required(1) put scalar(jn, jn, 1, 1, &[]);
    auftragsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    auftragsidentifikation_alt: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer_alt: optional(1) put scalar(an, an, 1, 99, &[]);
    wertpapierorderstatus: optional(1) put scalar(an, an, 1, 2, &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11"]);
    auftragsbezogene_informationen: optional(1) put scalar(txt, txt, 1, 2048, &[]);
    wichtige_informationen: list(1, 0, 99) put group(WichtigeInformationenV2);
);
value_serde!(hi::Hiwoa3, Body, new);
payload!(hi::Hiwoa3, "HIWOA", 3, true);
value_record!(hi::Hiwoa4, Segment,
    erneutes_senden_erforderlich: required(1) put scalar(jn, jn, 1, 1, &[]);
    auftragsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    auftragsidentifikation_alt: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer_alt: optional(1) put scalar(an, an, 1, 99, &[]);
    wertpapierorderstatus: optional(1) put scalar(an, an, 1, 2, &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11"]);
    auftragsbezogene_informationen: optional(1) put scalar(txt, txt, 1, 2048, &[]);
    wichtige_informationen: list(1, 0, 99) put group(WichtigeInformationenV2);
);
value_serde!(hi::Hiwoa4, Body, new);
payload!(hi::Hiwoa4, "HIWOA", 4, true);
payload!(hi::Hiwoas3, "HIWOAS", 3, true);
payload!(hi::Hiwoas4, "HIWOAS", 4, true);
payload!(hi::Hiwoh3, "HIWOH", 3, true);
payload!(hi::Hiwpd6, "HIWPD", 6, true);
payload!(hi::Hiwpds6, "HIWPDS", 6, true);
value_record!(hi::Hiwph3, Segment,
    wichtige_informationen: list(1, 0, 99) put group(WichtigeInformationenV2);
);
value_serde!(hi::Hiwph3, Body, new);
payload!(hi::Hiwph3, "HIWPH", 3, true);
payload!(hi::Hiwphs3, "HIWPHS", 3, true);
payload!(hi::Hiwpi3, "HIWPI", 3, true);
payload!(hi::Hiwpk3, "HIWPK", 3, true);
payload!(hi::Hiwpks3, "HIWPKS", 3, true);
value_record!(hi::Hiwpo3, Segment,
    erneutes_senden_erforderlich: required(1) put scalar(jn, jn, 1, 1, &[]);
    auftragsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer_splitting: optional(1) put scalar(an, an, 1, 99, &[]);
    wertpapierorderstatus: optional(1) put scalar(an, an, 1, 2, &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11"]);
    auftragsbezogene_informationen: optional(1) put scalar(txt, txt, 1, 2048, &[]);
    ausfuehrungsanzeige: optional(1) put scalar(bin, bin, 0, usize::MAX, &[]);
    wertpapierabrechnung: optional(1) put scalar(bin, bin, 0, usize::MAX, &[]);
    wichtige_informationen: list(1, 0, 99) put group(WichtigeInformationenV2);
);
value_serde!(hi::Hiwpo3, Body, new);
payload!(hi::Hiwpo3, "HIWPO", 3, true);
value_record!(hi::Hiwpo4, Segment,
    erneutes_senden_erforderlich: required(1) put scalar(jn, jn, 1, 1, &[]);
    auftragsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer_splitting: optional(1) put scalar(an, an, 1, 99, &[]);
    wertpapierorderstatus: optional(1) put scalar(an, an, 1, 2, &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11"]);
    auftragsbezogene_informationen: optional(1) put scalar(txt, txt, 1, 2048, &[]);
    ausfuehrungsanzeige: optional(1) put scalar(bin, bin, 0, usize::MAX, &[]);
    wertpapierabrechnung: optional(1) put scalar(bin, bin, 0, usize::MAX, &[]);
    wichtige_informationen: list(1, 0, 99) put group(WichtigeInformationenV2);
);
value_serde!(hi::Hiwpo4, Body, new);
payload!(hi::Hiwpo4, "HIWPO", 4, true);
value_record!(hi::Hiwpo5, Segment,
    erneutes_senden_erforderlich: required(1) put scalar(jn, jn, 1, 1, &[]);
    auftragsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer_splitting: optional(1) put scalar(an, an, 1, 99, &[]);
    wertpapierorderstatus: optional(1) put scalar(an, an, 1, 2, &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11"]);
    auftragsbezogene_informationen: optional(1) put scalar(txt, txt, 1, 2048, &[]);
    ausfuehrungsanzeige: optional(1) put scalar(bin, bin, 0, usize::MAX, &[]);
    wertpapierabrechnung: optional(1) put scalar(bin, bin, 0, usize::MAX, &[]);
    exante_offenlegung_pdf: optional(1) put scalar(bin, bin, 0, usize::MAX, &[]);
    zielmarktdaten: optional(1) put group(ZielmarktdatenV1);
    wichtige_informationen: list(1, 0, 99) put group(WichtigeInformationenV2);
);
value_serde!(hi::Hiwpo5, Body, new);
payload!(hi::Hiwpo5, "HIWPO", 5, true);
payload!(hi::Hiwpos3, "HIWPOS", 3, true);
payload!(hi::Hiwpos4, "HIWPOS", 4, true);
payload!(hi::Hiwpos5, "HIWPOS", 5, true);
value_record!(hi::Hiwpr3, Segment,
    wertpapierbezeichnung: required(1) put scalar(an, an, 1, 99, &[]);
    stammdaten_lieferbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    kursdaten_lieferbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    wertpapierinformationen_lieferbar: required(1) put scalar(jn, jn, 1, 1, &[]);
    wertpapierreferenz: list(1, 1, 9) put group(WertpapierreferenzV2);
);
value_serde!(hi::Hiwpr3, Body, new);
payload!(hi::Hiwpr3, "HIWPR", 3, true);
payload!(hi::Hiwprs3, "HIWPRS", 3, true);
value_record!(hi::Hiwps3, Segment,
    erneutes_senden_erforderlich: required(1) put scalar(jn, jn, 1, 1, &[]);
    auftragsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer: optional(1) put scalar(an, an, 1, 99, &[]);
    wertpapierorderstatus: optional(1) put scalar(an, an, 1, 2, &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11"]);
    auftragsbezogene_informationen: optional(1) put scalar(txt, txt, 1, 2048, &[]);
    wichtige_informationen: list(1, 0, 99) put group(WichtigeInformationenV2);
);
value_serde!(hi::Hiwps3, Body, new);
payload!(hi::Hiwps3, "HIWPS", 3, true);
value_record!(hi::Hiwsd3, Segment,
    wertpapierreferenz: required(1) put group(WertpapierreferenzV2);
    wertpapierbezeichnung: required(1) put scalar(an, an, 1, 99, &[]);
    einheit_der_effektennotiz: required(1) put scalar(an, an, 1, 1, &["1", "2", "3", "4", "9"]);
    wertpapierkategorie: required(1) put scalar(an, an, 1, 1, &["1", "2", "3", "4"]);
    wertpapierart: optional(1) put scalar(num, num, 1, 3, &[]);
    wertpapiergruppe: optional(1) put scalar(an, an, 1, 2, &[]);
    wertpapierart_text: optional(1) put scalar(an, an, 1, 99, &[]);
    depotwaehrung: optional(1) put scalar(parsed, an.as_str, 3, 3, &[]);
    abrechnungswaehrung: optional(1) put scalar(parsed, an.as_str, 3, 3, &[]);
    ordern_moeglich: optional(1) put scalar(an, an, 1, 1, &["0", "1", "2", "3", "4"]);
    risikoklasse_des_wertpapiers: optional(1) put scalar(an, an, 1, 2, &[]);
    emittent: optional(1) put scalar(num, num, 6, 6, &[]);
    weitere_informationen: optional(1) put scalar(txt, txt, 1, 2048, &[]);
    stammdaten_aktien: optional(1) put group(StammdatenAktienV2);
    stammdaten_renten: optional(1) put group(StammdatenRentenV2);
    stammdaten_fonds: optional(1) put group(StammdatenFondsV1);
    stammdaten_optionsscheine: optional(1) put group(StammdatenOptionsscheineV1);
    boersenplatzinformation: list(1, 0, 99) put group(BoersenplatzinformationV3);
);
value_serde!(hi::Hiwsd3, Body, new);
payload!(hi::Hiwsd3, "HIWSD", 3, true);
value_record!(hi::Hiwsd4, Segment,
    wertpapierreferenz: required(1) put group(WertpapierreferenzV2);
    wertpapierbezeichnung: required(1) put scalar(an, an, 1, 99, &[]);
    einheit_der_effektennotiz: required(1) put scalar(an, an, 1, 1, &["1", "2", "3", "4", "9"]);
    wertpapierkategorie: required(1) put scalar(an, an, 1, 1, &["1", "2", "3", "4"]);
    wertpapierart: optional(1) put scalar(num, num, 1, 3, &[]);
    wertpapiergruppe: optional(1) put scalar(an, an, 1, 2, &[]);
    wertpapierart_text: optional(1) put scalar(an, an, 1, 99, &[]);
    kennzeichen_komplexes_finanzinstrument: optional(1) put scalar(an, an, 1, 1, &["J", "K", "N"]);
    bestexecutionboersenplatz: optional(1) put scalar(an, an, 4, 4, &[]);
    depot: optional(1) put group(NationalAccount);
    kennzeichen_executiononlydepot: optional(1) put scalar(jn, jn, 1, 1, &[]);
    direkthandeldepot: optional(1) put scalar(jn, jn, 1, 1, &[]);
    depotwaehrung: optional(1) put scalar(parsed, an.as_str, 3, 3, &[]);
    abrechnungswaehrung: optional(1) put scalar(parsed, an.as_str, 3, 3, &[]);
    ordern_moeglich: optional(1) put scalar(an, an, 1, 1, &["0", "1", "2", "3", "4"]);
    risikoklasse_des_wertpapiers: optional(1) put scalar(an, an, 1, 2, &[]);
    emittent: optional(1) put scalar(num, num, 6, 6, &[]);
    weitere_informationen: optional(1) put scalar(txt, txt, 1, 2048, &[]);
    stammdaten_aktien: optional(1) put group(StammdatenAktienV2);
    stammdaten_renten: optional(1) put group(StammdatenRentenV2);
    stammdaten_fonds: optional(1) put group(StammdatenFondsV2);
    stammdaten_optionsscheine: optional(1) put group(StammdatenOptionsscheineV1);
    boersenplatzinformation: list(1, 0, 99) put group(BoersenplatzinformationV3);
);
value_serde!(hi::Hiwsd4, Body, new);
payload!(hi::Hiwsd4, "HIWSD", 4, true);
value_record!(hi::Hiwsd5, Segment,
    wertpapierreferenz: required(1) put group(WertpapierreferenzV2);
    wertpapierbezeichnung: required(1) put scalar(an, an, 1, 99, &[]);
    einheit_der_effektennotiz: required(1) put scalar(an, an, 1, 1, &["1", "2", "3", "4", "9"]);
    wertpapierkategorie: required(1) put scalar(an, an, 1, 1, &["1", "2", "3", "4"]);
    wertpapierart: optional(1) put scalar(num, num, 1, 3, &[]);
    wertpapiergruppe: optional(1) put scalar(an, an, 1, 2, &[]);
    wertpapierart_text: optional(1) put scalar(an, an, 1, 99, &[]);
    kennzeichen_komplexes_finanzinstrument: optional(1) put scalar(an, an, 1, 1, &["J", "K", "N"]);
    bestexecutionboersenplatz: optional(1) put scalar(an, an, 4, 4, &[]);
    depot: optional(1) put group(NationalAccount);
    kennzeichen_executiononlydepot: optional(1) put scalar(jn, jn, 1, 1, &[]);
    direkthandeldepot: optional(1) put scalar(jn, jn, 1, 1, &[]);
    depotwaehrung: optional(1) put scalar(parsed, an.as_str, 3, 3, &[]);
    abrechnungswaehrung: optional(1) put scalar(parsed, an.as_str, 3, 3, &[]);
    ordern_moeglich: optional(1) put scalar(an, an, 1, 1, &["0", "1", "2", "3", "4"]);
    risikoklasse_des_wertpapiers: optional(1) put scalar(an, an, 1, 2, &[]);
    emittent: optional(1) put scalar(num, num, 6, 6, &[]);
    weitere_informationen: optional(1) put scalar(txt, txt, 1, 2048, &[]);
    stammdaten_aktien: optional(1) put group(StammdatenAktienV2);
    stammdaten_renten: optional(1) put group(StammdatenRentenV2);
    stammdaten_fonds: optional(1) put group(StammdatenFondsV2);
    stammdaten_optionsscheine: optional(1) put group(StammdatenOptionsscheineV1);
    kennzeichen_priiprelevantes_wertpapier: required(1) put scalar(jn, jn, 1, 1, &[]);
    priipsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    link_kid_wai: optional(1) put scalar(txt, txt, 1, 2048, &[]);
    versionsnummer_link_kid_wai: optional(1) put scalar(an, an, 1, 99, &[]);
    hinweistext_link_kid_wai: optional(1) put scalar(txt, txt, 1, 2048, &[]);
    boersenplatzinformation: list(1, 0, 99) put group(BoersenplatzinformationV3);
);
value_serde!(hi::Hiwsd5, Body, new);
payload!(hi::Hiwsd5, "HIWSD", 5, true);
payload!(hi::Hiwsds3, "HIWSDS", 3, true);
payload!(hi::Hiwsds4, "HIWSDS", 4, true);
payload!(hi::Hiwsds5, "HIWSDS", 5, true);
payload!(hi::Hiwso3, "HIWSO", 3, true);
payload!(hi::Hizdas1, "HIZDAS", 1, true);
payload!(hi::Hizdfs1, "HIZDFS", 1, true);
payload!(hk::Hkadr1, "HKADR", 1, false);
payload!(hk::Hkaom2, "HKAOM", 2, false);
payload!(hk::Hkape1, "HKAPE", 1, false);
value_record!(hk::Hkapn1, Segment,
    nachrichtentyp: list(1, 1, usize::MAX) put scalar(an, an, 1, 3, &[]);
);
value_serde!(hk::Hkapn1, Body, new);
payload!(hk::Hkapn1, "HKAPN", 1, false);
payload!(hk::Hkaub6, "HKAUB", 6, false);
payload!(hk::Hkaub7, "HKAUB", 7, false);
payload!(hk::Hkaub8, "HKAUB", 8, false);
payload!(hk::Hkaub9, "HKAUB", 9, false);
payload!(hk::Hkaup1, "HKAUP", 1, false);
payload!(hk::Hkazk2, "HKAZK", 2, false);
payload!(hk::Hkbaz1, "HKBAZ", 1, false);
payload!(hk::Hkbbs1, "HKBBS", 1, false);
payload!(hk::Hkbbs2, "HKBBS", 2, false);
payload!(hk::Hkbmb1, "HKBMB", 1, false);
payload!(hk::Hkbme1, "HKBME", 1, false);
payload!(hk::Hkbme2, "HKBME", 2, false);
payload!(hk::Hkbml1, "HKBML", 1, false);
payload!(hk::Hkbsa1, "HKBSA", 1, false);
payload!(hk::Hkbsl1, "HKBSL", 1, false);
payload!(hk::Hkbva1, "HKBVA", 1, false);
payload!(hk::Hkbvb1, "HKBVB", 1, false);
payload!(hk::Hkbvd1, "HKBVD", 1, false);
payload!(hk::Hkbve1, "HKBVE", 1, false);
payload!(hk::Hkbvp1, "HKBVP", 1, false);
payload!(hk::Hkbvr1, "HKBVR", 1, false);
payload!(hk::Hkbvs1, "HKBVS", 1, false);
payload!(hk::Hkcan1, "HKCAN", 1, false);
payload!(hk::Hkcaz1, "HKCAZ", 1, false);
payload!(hk::Hkccm1, "HKCCM", 1, false);
payload!(hk::Hkcda1, "HKCDA", 1, false);
payload!(hk::Hkcdb1, "HKCDB", 1, false);
payload!(hk::Hkcde1, "HKCDE", 1, false);
payload!(hk::Hkcdl1, "HKCDL", 1, false);
payload!(hk::Hkcdn1, "HKCDN", 1, false);
payload!(hk::Hkcdu1, "HKCDU", 1, false);
payload!(hk::Hkcmb1, "HKCMB", 1, false);
payload!(hk::Hkcme1, "HKCME", 1, false);
payload!(hk::Hkcml1, "HKCML", 1, false);
payload!(hk::Hkcmu1, "HKCMU", 1, false);
payload!(hk::Hkcsa1, "HKCSA", 1, false);
payload!(hk::Hkcsb1, "HKCSB", 1, false);
payload!(hk::Hkcsb2, "HKCSB", 2, false);
payload!(hk::Hkcsl1, "HKCSL", 1, false);
payload!(hk::Hkcsu1, "HKCSU", 1, false);
value_record!(hk::Hkcta1, Segment,
    auftragsidentifikation: required(1) put scalar(an, an, 1, 99, &[]);
    kontoverbindung_international: required(1) put group(KontoverbindungInternationalV1);
    referenz: list(1, 0, usize::MAX) put scalar(an, an, 1, 99, &[]);
);
value_serde!(hk::Hkcta1, Body, new);
payload!(hk::Hkcta1, "HKCTA", 1, false);
payload!(hk::Hkctd1, "HKCTD", 1, false);
payload!(hk::Hkcub1, "HKCUB", 1, false);
payload!(hk::Hkcum1, "HKCUM", 1, false);
payload!(hk::Hkcva1, "HKCVA", 1, false);
payload!(hk::Hkcvb1, "HKCVB", 1, false);
payload!(hk::Hkcve1, "HKCVE", 1, false);
payload!(hk::Hkcvl1, "HKCVL", 1, false);
payload!(hk::Hkdbs1, "HKDBS", 1, false);
payload!(hk::Hkdbs2, "HKDBS", 2, false);
payload!(hk::Hkdda1, "HKDDA", 1, false);
payload!(hk::Hkddb1, "HKDDB", 1, false);
payload!(hk::Hkdde1, "HKDDE", 1, false);
payload!(hk::Hkddl1, "HKDDL", 1, false);
payload!(hk::Hkddn1, "HKDDN", 1, false);
payload!(hk::Hkddu1, "HKDDU", 1, false);
payload!(hk::Hkdmb1, "HKDMB", 1, false);
payload!(hk::Hkdmc1, "HKDMC", 1, false);
payload!(hk::Hkdme1, "HKDME", 1, false);
payload!(hk::Hkdme2, "HKDME", 2, false);
payload!(hk::Hkdml1, "HKDML", 1, false);
payload!(hk::Hkdsa1, "HKDSA", 1, false);
payload!(hk::Hkdsb1, "HKDSB", 1, false);
payload!(hk::Hkdsl1, "HKDSL", 1, false);
payload!(hk::Hkdsw1, "HKDSW", 1, false);
payload!(hk::Hkdvk2, "HKDVK", 2, false);
payload!(hk::Hkeca1, "HKECA", 1, false);
payload!(hk::Hkeka3, "HKEKA", 3, false);
payload!(hk::Hkeka4, "HKEKA", 4, false);
payload!(hk::Hkeka5, "HKEKA", 5, false);
payload!(hk::Hkeka6, "HKEKA", 6, false);
payload!(hk::Hkekb1, "HKEKB", 1, false);
payload!(hk::Hkekp1, "HKEKP", 1, false);
payload!(hk::Hkekp2, "HKEKP", 2, false);
payload!(hk::Hkeue2, "HKEUE", 2, false);
payload!(hk::Hkfda3, "HKFDA", 3, false);
payload!(hk::Hkfdb3, "HKFDB", 3, false);
payload!(hk::Hkfdl3, "HKFDL", 3, false);
payload!(hk::Hkfds3, "HKFDS", 3, false);
payload!(hk::Hkfga4, "HKFGA", 4, false);
payload!(hk::Hkfgb4, "HKFGB", 4, false);
payload!(hk::Hkfgk3, "HKFGK", 3, false);
payload!(hk::Hkfgn4, "HKFGN", 4, false);
payload!(hk::Hkfgp4, "HKFGP", 4, false);
payload!(hk::Hkfgw4, "HKFGW", 4, false);
payload!(hk::Hkfpb1, "HKFPB", 1, false);
payload!(hk::Hkfpb2, "HKFPB", 2, false);
value_record!(hk::Hkfpo2, Segment,
    depot: required(1) put group(NationalAccount);
    auftragsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer: optional(1) put scalar(an, an, 1, 99, &[]);
    wertpapierorder: optional(1) put scalar(bin, bin, 0, usize::MAX, &[]);
    festpreisangebotsnummer: optional(1) put scalar(an, an, 1, 30, &[]);
    verrechnungskonto: optional(1) put group(NationalAccount);
    referenz_auf_wichtige_informationen: list(1, 0, 99) put group(ReferenzAufWichtigeInformationenV2);
);
value_serde!(hk::Hkfpo2, Body, new);
payload!(hk::Hkfpo2, "HKFPO", 2, false);
value_record!(hk::Hkfpo3, Segment,
    depot: required(1) put group(NationalAccount);
    auftragsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer: optional(1) put scalar(an, an, 1, 99, &[]);
    wertpapierorder: optional(1) put scalar(bin, bin, 0, usize::MAX, &[]);
    festpreisangebotsnummer: optional(1) put scalar(an, an, 1, 30, &[]);
    verrechnungskonto: optional(1) put group(KontoverbindungInternationalV1);
    priipsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    link_kid_wai: optional(1) put scalar(txt, txt, 1, 2048, &[]);
    versionsnummer_link_kid_wai: optional(1) put scalar(an, an, 1, 99, &[]);
    maximale_anzahl_eintraege: optional(1) put scalar(bounded, bounded, 1, 4, &[], 1..=u64::MAX);
    aufsetzpunkt: optional(1) put scalar(an, an, 1, 35, &[]);
    referenz_auf_wichtige_informationen: list(1, 0, 99) put group(ReferenzAufWichtigeInformationenV2);
);
value_serde!(hk::Hkfpo3, Body, new);
payload!(hk::Hkfpo3, "HKFPO", 3, false);
payload!(hk::Hkfpw4, "HKFPW", 4, false);
payload!(hk::Hkfra1, "HKFRA", 1, false);
value_record!(hk::Hkfrd2, Segment,
    kreditinstitutskennung: optional(1) put group(BankId);
    konto_depotnummer: optional(1) put scalar(an, an, 1, 30, &[]);
    jahr_der_gueltigkeit: list(1, 0, 9) put scalar(num, num, 4, 4, &[]);
);
value_serde!(hk::Hkfrd2, Body, new);
payload!(hk::Hkfrd2, "HKFRD", 2, false);
value_record!(hk::Hkfrd3, Segment,
    kreditinstitutskennung: optional(1) put group(BankId);
    konto_depotnummer: optional(1) put scalar(an, an, 1, 30, &[]);
    jahr_der_gueltigkeit: list(1, 0, 9) put scalar(num, num, 4, 4, &[]);
);
value_serde!(hk::Hkfrd3, Body, new);
payload!(hk::Hkfrd3, "HKFRD", 3, false);
payload!(hk::Hkfrl1, "HKFRL", 1, false);
payload!(hk::Hkfrn1, "HKFRN", 1, false);
payload!(hk::Hkgam4, "HKGAM", 4, false);
payload!(hk::Hkinf4, "HKINF", 4, false);
payload!(hk::Hkipe1, "HKIPE", 1, false);
payload!(hk::Hkipe2, "HKIPE", 2, false);
payload!(hk::Hkipm1, "HKIPM", 1, false);
payload!(hk::Hkipm2, "HKIPM", 2, false);
payload!(hk::Hkips1, "HKIPS", 1, false);
payload!(hk::Hkipz2, "HKIPZ", 2, false);
payload!(hk::Hkiss1, "HKISS", 1, false);
payload!(hk::Hkkaa1, "HKKAA", 1, false);
payload!(hk::Hkkaa2, "HKKAA", 2, false);
payload!(hk::Hkkan6, "HKKAN", 6, false);
payload!(hk::Hkkas2, "HKKAS", 2, false);
payload!(hk::Hkkau1, "HKKAU", 1, false);
payload!(hk::Hkkau2, "HKKAU", 2, false);
payload!(hk::Hkkau3, "HKKAU", 3, false);
payload!(hk::Hkkaz6, "HKKAZ", 6, false);
payload!(hk::Hkkdd1, "HKKDD", 1, false);
payload!(hk::Hkkdm5, "HKKDM", 5, false);
payload!(hk::Hkkia4, "HKKIA", 4, false);
payload!(hk::Hkkif2, "HKKIF", 2, false);
payload!(hk::Hknea2, "HKNEA", 2, false);
value_record!(hk::Hknez2, Segment,
    depot: required(1) put group(NationalAccount);
    auftragsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer: optional(1) put scalar(an, an, 1, 99, &[]);
    wertpapierorder: optional(1) put scalar(bin, bin, 0, usize::MAX, &[]);
    beguenstigter: optional(1) put group(AdresseV2);
    geburtsdatum_beguenstigter: optional(1) put scalar(dat, dat, 8, 8, &[]);
    verrechnungskonto: optional(1) put group(NationalAccount);
    referenz_auf_wichtige_informationen: list(1, 0, 99) put group(ReferenzAufWichtigeInformationenV2);
);
value_serde!(hk::Hknez2, Body, new);
payload!(hk::Hknez2, "HKNEZ", 2, false);
value_record!(hk::Hknez3, Segment,
    depot: required(1) put group(NationalAccount);
    auftragsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer: optional(1) put scalar(an, an, 1, 99, &[]);
    wertpapierorder: optional(1) put scalar(bin, bin, 0, usize::MAX, &[]);
    beguenstigter: optional(1) put group(AdresseV2);
    geburtsdatum_beguenstigter: optional(1) put scalar(dat, dat, 8, 8, &[]);
    verrechnungskonto: optional(1) put group(KontoverbindungInternationalV1);
    priipsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    link_kid_wai: optional(1) put scalar(txt, txt, 1, 2048, &[]);
    versionsnummer_link_kid_wai: optional(1) put scalar(an, an, 1, 99, &[]);
    maximale_anzahl_eintraege: optional(1) put scalar(bounded, bounded, 1, 4, &[], 1..=u64::MAX);
    aufsetzpunkt: optional(1) put scalar(an, an, 1, 35, &[]);
    referenz_auf_wichtige_informationen: list(1, 0, 99) put group(ReferenzAufWichtigeInformationenV2);
);
value_serde!(hk::Hknez3, Body, new);
payload!(hk::Hknez3, "HKNEZ", 3, false);
payload!(hk::Hkoan2, "HKOAN", 2, false);
payload!(hk::Hkoan3, "HKOAN", 3, false);
payload!(hk::Hkoan4, "HKOAN", 4, false);
payload!(hk::Hkpba1, "HKPBA", 1, false);
payload!(hk::Hkpcr1, "HKPCR", 1, false);
payload!(hk::Hkpcr2, "HKPCR", 2, false);
payload!(hk::Hkpka1, "HKPKA", 1, false);
payload!(hk::Hkpka2, "HKPKA", 2, false);
payload!(hk::Hkpkb1, "HKPKB", 1, false);
payload!(hk::Hkpkb2, "HKPKB", 2, false);
value_record!(hk::Hkpks1, Segment,
    sachgebietsindex: optional(1) put scalar(num, num, 1, 2, &[]);
    dokumentid: optional(1) put scalar(an, an, 1, 256, &[]);
    betrefftext: required(1) put scalar(an, an, 1, 80, &[]);
    konversation: required(1) put group(KonversationV1);
    kontaktartindex: slots(1, 0, 99) put scalar(num, num, 1, 2, &[]);
    dateiname: optional(1) put scalar(an, an, 1, 256, &[]);
);
value_serde!(hk::Hkpks1, Body, new);
payload!(hk::Hkpks1, "HKPKS", 1, false);
payload!(hk::Hkpna1, "HKPNA", 1, false);
value_record!(hk::Hkpnl1, Segment,
    dokumentid: list(1, 1, usize::MAX) put scalar(an, an, 1, 256, &[]);
);
value_serde!(hk::Hkpnl1, Body, new);
payload!(hk::Hkpnl1, "HKPNL", 1, false);
payload!(hk::Hkpof1, "HKPOF", 1, false);
payload!(hk::Hkppb1, "HKPPB", 1, false);
payload!(hk::Hkppd1, "HKPPD", 1, false);
payload!(hk::Hkppd2, "HKPPD", 2, false);
payload!(hk::Hkppe1, "HKPPE", 1, false);
payload!(hk::Hkppl1, "HKPPL", 1, false);
payload!(hk::Hkpvb1, "HKPVB", 1, false);
payload!(hk::Hkpvb2, "HKPVB", 2, false);
payload!(hk::Hkpvl1, "HKPVL", 1, false);
payload!(hk::Hkpvl2, "HKPVL", 2, false);
payload!(hk::Hkpwa1, "HKPWA", 1, false);
payload!(hk::Hkpwa2, "HKPWA", 2, false);
payload!(hk::Hkpwb1, "HKPWB", 1, false);
payload!(hk::Hkpwb2, "HKPWB", 2, false);
payload!(hk::Hkpwe1, "HKPWE", 1, false);
payload!(hk::Hkpwe2, "HKPWE", 2, false);
payload!(hk::Hkpwl1, "HKPWL", 1, false);
payload!(hk::Hkqtg1, "HKQTG", 1, false);
payload!(hk::Hkscc1, "HKSCC", 1, false);
value_record!(hk::Hkspa1, Segment,
    kontoverbindung: list(1, 0, 999) put group(NationalAccount);
);
value_serde!(hk::Hkspa1, Body, new);
payload!(hk::Hkspa1, "HKSPA", 1, false);
value_record!(hk::Hkspa2, Segment,
    kontoverbindung: slots(1, 0, 999) put group(NationalAccount);
    maximale_anzahl_eintraege: optional(1) put scalar(bounded, bounded, 1, 4, &[], 1..=u64::MAX);
    aufsetzpunkt: optional(1) put scalar(an, an, 1, 35, &[]);
);
value_serde!(hk::Hkspa2, Body, new);
payload!(hk::Hkspa2, "HKSPA", 2, false);
value_record!(hk::Hkspa3, Segment,
    kontoverbindung: slots(1, 0, 999) put group(NationalAccount);
    maximale_anzahl_eintraege: optional(1) put scalar(bounded, bounded, 1, 4, &[], 1..=u64::MAX);
    aufsetzpunkt: optional(1) put scalar(an, an, 1, 35, &[]);
);
value_serde!(hk::Hkspa3, Body, new);
payload!(hk::Hkspa3, "HKSPA", 3, false);
value_record!(hk::Hksrb2, Segment,
    kontoverbindung_auftraggeber: required(1) put group(NationalAccount);
    produktart_sorten_reiseschecks: required(1) put scalar(an, an, 1, 1, &["1", "2", "3"]);
    konditionenversion: optional(1) put scalar(an, an, 1, 10, &[]);
    auslieferungsart: optional(1) put scalar(an, an, 1, 1, &["1", "2", "3", "4"]);
    abweichende_lieferadresse: optional(1) put group(AdresseV2);
    abweichende_geschaeftsstelle: optional(1) put scalar(an, an, 1, 35, &[]);
    gewuenschtes_ausfuehrungsdatum: optional(1) put scalar(dat, dat, 8, 8, &[]);
    bestellung: list(1, 1, 99) put group(BestellungV2);
);
value_serde!(hk::Hksrb2, Body, new);
payload!(hk::Hksrb2, "HKSRB", 2, false);
payload!(hk::Hksrk2, "HKSRK", 2, false);
payload!(hk::Hkssr1, "HKSSR", 1, false);
payload!(hk::Hkszt1, "HKSZT", 1, false);
payload!(hk::Hktmv3, "HKTMV", 3, false);
payload!(hk::Hkvdb3, "HKVDB", 3, false);
payload!(hk::Hkvmk1, "HKVMK", 1, false);
payload!(hk::Hkwdu5, "HKWDU", 5, false);
payload!(hk::Hkwek1, "HKWEK", 1, false);
value_record!(hk::Hkwfo2, Segment,
    depot: required(1) put group(NationalAccount);
    auftragsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer: optional(1) put scalar(an, an, 1, 99, &[]);
    wertpapierorder: optional(1) put scalar(bin, bin, 0, usize::MAX, &[]);
    verrechnungskonto: optional(1) put group(NationalAccount);
    wiederanlagerabatt: optional(1) put scalar(jn, jn, 1, 1, &[]);
    referenz_auf_wichtige_informationen: list(1, 0, 99) put group(ReferenzAufWichtigeInformationenV2);
);
value_serde!(hk::Hkwfo2, Body, new);
payload!(hk::Hkwfo2, "HKWFO", 2, false);
value_record!(hk::Hkwfo3, Segment,
    depot: required(1) put group(NationalAccount);
    auftragsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer: optional(1) put scalar(an, an, 1, 99, &[]);
    wertpapierorder: optional(1) put scalar(bin, bin, 0, usize::MAX, &[]);
    verrechnungskonto: optional(1) put group(KontoverbindungInternationalV1);
    wiederanlagerabatt: optional(1) put scalar(jn, jn, 1, 1, &[]);
    priipsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    link_kid_wai: optional(1) put scalar(txt, txt, 1, 2048, &[]);
    versionsnummer_link_kid_wai: optional(1) put scalar(an, an, 1, 99, &[]);
    maximale_anzahl_eintraege: optional(1) put scalar(bounded, bounded, 1, 4, &[], 1..=u64::MAX);
    aufsetzpunkt: optional(1) put scalar(an, an, 1, 35, &[]);
    referenz_auf_wichtige_informationen: list(1, 0, 99) put group(ReferenzAufWichtigeInformationenV2);
);
value_serde!(hk::Hkwfo3, Body, new);
payload!(hk::Hkwfo3, "HKWFO", 3, false);
payload!(hk::Hkwfp3, "HKWFP", 3, false);
value_record!(hk::Hkwoa3, Segment,
    depot: required(1) put group(NationalAccount);
    auftragsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer: optional(1) put scalar(an, an, 1, 99, &[]);
    art_des_limits: optional(1) put scalar(an, an, 4, 4, &[]);
    preislimit: optional(1) put group(Amount);
    prozentlimit: optional(1) put scalar(parsed, wrt, 1, 15, &[]);
    art_des_zeitlimits: optional(1) put scalar(an, an, 4, 4, &[]);
    zeitlimit: optional(1) put scalar(dat, dat, 8, 8, &[]);
    verrechnungskonto: optional(1) put group(NationalAccount);
    nominale: optional(1) put scalar(parsed, wrt, 1, 15, &[]);
    telefon: optional(1) put scalar(an, an, 1, 35, &[]);
    referenz_auf_wichtige_informationen: list(1, 0, 99) put group(ReferenzAufWichtigeInformationenV2);
);
value_serde!(hk::Hkwoa3, Body, new);
payload!(hk::Hkwoa3, "HKWOA", 3, false);
payload!(hk::Hkwoh3, "HKWOH", 3, false);
payload!(hk::Hkwpd6, "HKWPD", 6, false);
value_record!(hk::Hkwph3, Segment,
    depot: required(1) put group(NationalAccount);
    auftragsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer: optional(1) put scalar(an, an, 1, 99, &[]);
    referenz_auf_wichtige_informationen: list(1, 0, 99) put group(ReferenzAufWichtigeInformationenV2);
);
value_serde!(hk::Hkwph3, Body, new);
payload!(hk::Hkwph3, "HKWPH", 3, false);
payload!(hk::Hkwpi3, "HKWPI", 3, false);
payload!(hk::Hkwpk3, "HKWPK", 3, false);
value_record!(hk::Hkwpo3, Segment,
    depot: required(1) put group(NationalAccount);
    auftragsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer: optional(1) put scalar(an, an, 1, 99, &[]);
    wertpapierorder: optional(1) put scalar(bin, bin, 0, usize::MAX, &[]);
    verrechnungskonto: optional(1) put group(NationalAccount);
    referenz_auf_wichtige_informationen: list(1, 0, 99) put group(ReferenzAufWichtigeInformationenV2);
);
value_serde!(hk::Hkwpo3, Body, new);
payload!(hk::Hkwpo3, "HKWPO", 3, false);
value_record!(hk::Hkwpo4, Segment,
    depot: required(1) put group(NationalAccount);
    auftragsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer: optional(1) put scalar(an, an, 1, 99, &[]);
    wertpapierorder: optional(1) put scalar(bin, bin, 0, usize::MAX, &[]);
    verrechnungskonto: optional(1) put group(KontoverbindungInternationalV1);
    referenz_auf_wichtige_informationen: list(1, 0, 99) put group(ReferenzAufWichtigeInformationenV2);
);
value_serde!(hk::Hkwpo4, Body, new);
payload!(hk::Hkwpo4, "HKWPO", 4, false);
value_record!(hk::Hkwpo5, Segment,
    depot: required(1) put group(NationalAccount);
    auftragsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer: optional(1) put scalar(an, an, 1, 99, &[]);
    wertpapierorder: optional(1) put scalar(bin, bin, 0, usize::MAX, &[]);
    verrechnungskonto: optional(1) put group(KontoverbindungInternationalV1);
    priipsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    link_kid_wai: optional(1) put scalar(txt, txt, 1, 2048, &[]);
    versionsnummer_link_kid_wai: optional(1) put scalar(an, an, 1, 99, &[]);
    maximale_anzahl_eintraege: optional(1) put scalar(bounded, bounded, 1, 4, &[], 1..=u64::MAX);
    aufsetzpunkt: optional(1) put scalar(an, an, 1, 35, &[]);
    referenz_auf_wichtige_informationen: list(1, 0, 99) put group(ReferenzAufWichtigeInformationenV2);
);
value_serde!(hk::Hkwpo5, Body, new);
payload!(hk::Hkwpo5, "HKWPO", 5, false);
payload!(hk::Hkwpr3, "HKWPR", 3, false);
value_record!(hk::Hkwps3, Segment,
    depot: optional(1) put group(NationalAccount);
    auftragsidentifikation: optional(1) put scalar(an, an, 1, 99, &[]);
    ordernummer: optional(1) put scalar(an, an, 1, 99, &[]);
    referenz_auf_wichtige_informationen: list(1, 0, 99) put group(ReferenzAufWichtigeInformationenV2);
);
value_serde!(hk::Hkwps3, Body, new);
payload!(hk::Hkwps3, "HKWPS", 3, false);
payload!(hk::Hkwsd3, "HKWSD", 3, false);
payload!(hk::Hkwsd4, "HKWSD", 4, false);
payload!(hk::Hkwsd5, "HKWSD", 5, false);
payload!(hk::Hkwso3, "HKWSO", 3, false);
payload!(hk::Hkwso4, "HKWSO", 4, false);
payload!(hk::Hkwso5, "HKWSO", 5, false);
payload!(hk::Hkzda1, "HKZDA", 1, false);
payload!(hk::Hkzdf1, "HKZDF", 1, false);
payload!(hk::Hkzdl1, "HKZDL", 1, false);
