//! Checks mandatory boolean groups against the bundled FinTS 3.0 Messages -
//! Multibankfaehige Geschaeftsvorfaelle (15.04.2022). Each fixture cites the
//! printed pages where the segment (C) and its referenced DEG (D) start.
//! Field lists follow the numbered dictionary rows extracted with Ghostscript
//! `txtwrite`, independently of the catalog inventory.

use finster::{catalog::parameters::Parameters, parse_message, wire::ParsedSegment};

/// Describes a segment and projects its named fields into dictionary order.
struct Group {
    /// Segment identifier.
    id: &'static str,
    /// Segment version, not the version of the referenced DEG.
    version: u16,
    /// Ordered dictionary fields, used for cardinality and diagnostics.
    names: &'static [&'static str],
    /// Reads the named flags from the expected dispatch variant.
    flags: fn(Parameters) -> Vec<bool>,
}

/// Binds a PDF row list to its typed fields without using codec metadata.
macro_rules! group {
    ($id:literal, $ver:literal, $variant:ident, $($field:ident),+) => {
        Group { id: $id, version: $ver, names: &[$(stringify!($field)),+],
            flags: |p| match p {
                Parameters::$variant(body) => vec![$(body.$field),+],
                other => panic!("expected {}, got {other:?}", stringify!($variant)),
            },
        }
    };
}

/// Lists fixtures in segment-table order (C page / D page).
const GROUPS: &[Group] = &[
    group!(
        "HIVMKS",
        1,
        HivmksV1,
        eingabe_anzahl_eintraege_erlaubt,
        alle_konten_erlaubt
    ), // 44/847
    group!(
        "HIKIFS",
        4,
        HikifsV4,
        eingabe_anzahl_eintraege_erlaubt,
        alle_konten_erlaubt
    ), // 63/802
    group!(
        "HIKIFS",
        5,
        HikifsV5,
        eingabe_anzahl_eintraege_erlaubt,
        alle_konten_erlaubt
    ), // 66/802
    group!(
        "HIKIFS",
        6,
        HikifsV6,
        eingabe_anzahl_eintraege_erlaubt,
        alle_konten_erlaubt
    ), // 69/802
    group!(
        "HIKIFS",
        7,
        HikifsV7,
        eingabe_anzahl_eintraege_erlaubt,
        alle_konten_erlaubt
    ), // 72/802
    group!(
        "HIUTAS",
        1,
        HiutasV1,
        eingabe_anzahl_eintraege_erlaubt,
        alle_konten_erlaubt
    ), // 84/845
    group!(
        "HIEKPS",
        1,
        HiekpsV1,
        kontoauszugsnummer_erlaubt,
        quittierung_benoetigt,
        eingabe_anzahl_eintraege_erlaubt
    ), // 90/801
    group!(
        "HIEKPS",
        2,
        HiekpsV2,
        kontoauszugsnummer_erlaubt,
        quittierung_benoetigt,
        eingabe_anzahl_eintraege_erlaubt,
        base64_kodiert
    ), // 92/801
    group!(
        "HIFGAS",
        4,
        HifgasV4,
        belastungskonto_aenderbar,
        wiederanlagekennzeichen_aenderbar,
        kontoauszugskennzeichen_aenderbar,
        ausbuchungskonto_aenderbar,
        zinsgutschriftkonto_aenderbar
    ), // 102/794
    group!(
        "HIWPSS",
        3,
        HiwpssV3,
        depot_erforderlich,
        wichtige_informationen_verpflichtend
    ), // 153/851
    group!("HIWPIS", 3, HiwpisV3, depot_erforderlich), // 205/847
    group!("HIWEKS", 1, HiweksV1, bestaetigungstext_strukturiert), // 335/853
    group!(
        "HIEKBS",
        1,
        HiekbsV1,
        bestaetigungstext_strukturiert,
        willenserklaerung_erforderlich
    ), // 338/791
    group!("HIPNAS", 1, HipnasV1, eingabe_anzahl_eintraege_erlaubt), // 340/811
    group!(
        "HIAPNS",
        1,
        HiapnsV1,
        bestaetigungstext_strukturiert,
        willenserklaerung_erforderlich
    ), // 342/811
    group!(
        "HIPNLS",
        1,
        HipnlsV1,
        loeschung_ungelesener_nachrichten_erlaubt
    ), // 355/810
    group!(
        "HIBVAS",
        1,
        HibvasV1,
        offline_autorisierungslimit_erforderlich
    ), // 367/792
    group!(
        "HICSBS",
        1,
        HicsbsV1,
        eingabe_anzahl_eintraege_erlaubt,
        zeitraum_moeglich
    ), // 397/774
    group!("HICSLS", 1, HicslsV1, senden_der_auftragsdaten_erforderlich), // 403/805
    group!("HICVBS", 1, HicvbsV1, eingabe_anzahl_eintraege_erlaubt), // 430/776
    group!("HICVLS", 1, HicvlsV1, senden_der_auftragsdaten_erforderlich), // 432/846
    group!(
        "HIDBSS",
        1,
        HidbssV1,
        eingabe_anzahl_eintraege_erlaubt,
        zeitraum_moeglich
    ), // 451/772
    group!("HIDSLS", 1, HidslsV1, senden_der_auftragsdaten_erforderlich), // 455/805
    group!(
        "HIBBSS",
        1,
        HibbssV1,
        eingabe_anzahl_eintraege_erlaubt,
        zeitraum_moeglich
    ), // 467/773
    group!("HICUBS", 1, HicubsV1, eingabe_anzahl_eintraege_erlaubt), // 494/791
    group!(
        "HICMBS",
        1,
        HicmbsV1,
        eingabe_anzahl_eintraege_erlaubt,
        zeitraum_moeglich
    ), // 514/774
    group!(
        "HIDMBS",
        1,
        HidmbsV1,
        eingabe_anzahl_eintraege_erlaubt,
        zeitraum_moeglich
    ), // 529/774
    group!(
        "HIBMBS",
        1,
        HibmbsV1,
        eingabe_anzahl_eintraege_erlaubt,
        zeitraum_moeglich
    ), // 541/773
    group!(
        "HIBAZS",
        1,
        HibazsV1,
        alle_konten_erlaubt,
        eingabe_anzahl_eintraege_erlaubt,
        zeitraum_moeglich
    ), // 571/776
    group!("HIPKBS", 1, HipkbsV1, eigene_kontoverbindung_erforderlich), // 578/812
    group!("HIPKBS", 2, HipkbsV2, eigene_kontoverbindung_erforderlich), // 580/812
    group!(
        "HIPKAS",
        1,
        HipkasV1,
        eigene_kontoverbindung_erforderlich,
        deaktivieren_tppschnittstelle_konfigurierbar,
        anzahl_tage_ohne_sca_konfigurierbar,
        anzahl_unbedienter_abrufe_pro_tag_konfigurierbar,
        whitelist_verwenden_konfigurierbar,
        zahlung_an_sich_selbst_konfigurierbar,
        maximaler_kleinbetrag_konfigurierbar,
        summe_kleinbetragszahlungen_in_folge_konfigurierbar,
        anzahl_kleinbetragszahlungen_in_folge_konfigurierbar,
        tra_verwenden_konfigurierbar,
        maximaler_betrag_gemaess_tra_konfigurierbar
    ), // 583/812
    group!(
        "HIPKAS",
        2,
        HipkasV2,
        eigene_kontoverbindung_erforderlich,
        scaausnahmen_verwenden_fuer_kontozugriff_erlaubt,
        anzahl_tage_ohne_sca_konfigurierbar,
        status_whitelist_zahlungsempfaengerkonten_konfigurierbar,
        zahlung_an_sich_selbst_konfigurierbar,
        scaausnahmen_verwenden_fuer_kleinbetragszahlungen_erlaubt,
        maximaler_kleinbetrag_konfigurierbar,
        summe_kleinbetragszahlungen_in_folge_konfigurierbar,
        anzahl_kleinbetragszahlungen_in_folge_konfigurierbar
    ), // 585/813
    group!(
        "HIPVLS",
        2,
        HipvlsV2,
        eigene_kontoverbindung_erforderlich,
        senden_der_tpp_informationen_erforderlich
    ), // 596/789
    group!(
        "HIFPBS",
        2,
        HifpbsV2,
        eigene_kontoverbindung_erforderlich,
        eingabe_anzahl_eintraege_erlaubt,
        alle_konten_erlaubt
    ), // 605/816
    group!("HIPWES", 2, HipwesV2, eigene_kontoverbindung_erforderlich), // 609/790
    group!(
        "HIPWAS",
        2,
        HipwasV2,
        eigene_kontoverbindung_erforderlich,
        aendern_name_whitelist_eintrag_erlaubt,
        aendern_sepaname_beguenstigter_erlaubt,
        aendern_kontoverbindung_international_beguenstigter_erlaubt
    ), // 614/790
];

/// Parses the fixture as wire syntax before testing the catalog constraints.
fn parse(packet: &str) -> ParsedSegment {
    parse_message(packet.as_bytes())
        .expect("valid wire syntax")
        .pop()
        .expect("fixture segment")
}

/// Sets one PDF row at a time so even swaps of nonadjacent fields are visible.
#[test]
fn named_fields_match_wire_positions() {
    for g in GROUPS {
        let n = g.names.len();
        for active in 0..=n {
            let flags: Vec<_> = (0..n).map(|i| i == active).collect();
            let wire = flags
                .iter()
                .map(|&f| if f { "J" } else { "N" })
                .collect::<Vec<_>>()
                .join(":");
            let packet = format!("{}:7:{}:5+2+1+3+{wire}'", g.id, g.version);
            let p = Parameters::decode(&parse(&packet))
                .expect("valid parameters")
                .expect("recognized layout");
            assert_eq!((g.flags)(p), flags, "{packet} {:?}", g.names);
            assert_eq!(
                p.encode(7, Some(5)).expect("encode parameters"),
                packet.as_bytes(),
                "{packet}"
            );
        }
    }
}

/// Requires the HKVVB reference even when every body field is valid.
#[test]
fn groups_require_a_reference_in_both_directions() {
    for g in GROUPS {
        let flags = vec!["J"; g.names.len()].join(":");
        let packet = format!("{}:7:{}+2+1+3+{flags}'", g.id, g.version);
        assert!(Parameters::decode(&parse(&packet)).is_err(), "{packet}");
        let with_reference = packet.replacen('+', ":5+", 1);
        let p = Parameters::decode(&parse(&with_reference))
            .expect("valid parameters")
            .expect("recognized layout");
        assert!(p.encode(7, None).is_err(), "{packet}");
    }
}

/// Rejects absent, truncated, extended, and non-boolean parameter groups.
#[test]
fn malformed_groups_are_rejected() {
    for g in GROUPS {
        let prefix = format!("{}:7:{}:5+2+1+3", g.id, g.version);
        let n = g.names.len();
        let fields = vec!["J"; n];
        let valid = fields.join(":");
        let mut tails = vec![String::new(), format!("+{valid}:N"), format!("+{valid}+N")];
        if n > 1 {
            tails.push(format!("+{}", fields[..n - 1].join(":")));
        }
        for i in 0..n {
            for invalid in ["X", "@1@J", ""] {
                let mut bad = fields.clone();
                bad[i] = invalid;
                tails.push(format!("+{}", bad.join(":")));
            }
        }
        for tail in tails {
            let packet = format!("{prefix}{tail}'");
            assert!(
                Parameters::decode(&parse(&packet)).is_err(),
                "accepted {packet}"
            );
        }
    }
}
