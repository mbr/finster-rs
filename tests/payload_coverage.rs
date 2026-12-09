//! Cross-checks both codecs for every recognized wire layout.

#[path = "payload_coverage/fixtures.rs"]
mod fixtures;

use std::collections::{BTreeMap, BTreeSet};

use finster::{
    administration, business, catalog, extensions,
    extensions::vop,
    parse_message, schema, security,
    segments::{SegmentPayload, SerdeSegmentPayload},
    wire::{ParsedSegment, writer::MessageWriter},
};
use serde::{Serialize, de::DeserializeOwned};

/// Identifies a compiled payload and its concrete differential check.
type Checks =
    BTreeMap<(&'static str, u16), fn(&ParsedSegment, &[u8], bool) -> Result<(), &'static str>>;

/// Checks each decoder's output using the opposite encoder.
fn compare<T: SerdeSegmentPayload + Serialize>(
    segment: &ParsedSegment,
    wire: &[u8],
    check_reference: bool,
) -> Result<(), &'static str> {
    let body_at = wire
        .iter()
        .position(|b| matches!(b, b'+' | b'\''))
        .ok_or("missing header")?;
    let legacy = segment.decode_as::<T>().map_err(|_| "legacy decode")?;
    let mut encoded = Vec::new();
    MessageWriter::new(&mut encoded)
        .write_payload(segment.seg_num(), segment.reference(), &legacy)
        .map_err(|_| "Serde encode")?;
    if encoded != wire {
        return Err("Serde encoding of legacy value differs from fixture");
    }
    let derived = segment.decode_serde_as::<T>().map_err(|_| "Serde decode")?;
    if !derived.matches_header(segment.seg_num(), segment.reference()) {
        return Err("Serde value lost header provenance");
    }
    let mut bytes = Vec::new();
    let mut writer = MessageWriter::new(&mut bytes);
    {
        let mut out = match segment.reference() {
            Some(r) => writer.segment_with_reference(T::TYPE, segment.seg_num(), T::VERSION, r),
            None => writer.segment(T::TYPE, segment.seg_num(), T::VERSION),
        }
        .map_err(|_| "legacy header")?;
        derived.write(&mut out).map_err(|_| "legacy encode")?;
    }
    if bytes != wire {
        return Err("legacy encoding of Serde value differs from fixture");
    }
    if check_reference {
        let reference = if segment.reference().is_some() {
            ""
        } else {
            ":1"
        };
        let mut wrong = format!(
            "{}:{}:{}{reference}",
            T::TYPE,
            segment.seg_num(),
            T::VERSION
        )
        .into_bytes();
        wrong.extend_from_slice(&wire[body_at..]);
        let invalid = parsed(&wrong);
        if invalid.decode_as::<T>().is_ok() || invalid.decode_serde_as::<T>().is_ok() {
            return Err("accepted incorrect reference policy");
        }
    }
    Ok(())
}

/// Parses one framed packet without interpreting its body.
fn parsed(wire: &[u8]) -> ParsedSegment {
    let [segment] = parse_message(wire)
        .expect("valid fixture framing")
        .try_into()
        .expect("one segment");
    segment
}

/// Checks the public name against its encoding identity, not just its existence.
fn register<T: SerdeSegmentPayload + Serialize>(checks: &mut Checks, name: &str) {
    assert_eq!(std::any::type_name::<T>().rsplit("::").next(), Some(name));
    assert_eq!(
        format!("{}{}", T::TYPE, T::VERSION),
        name.to_ascii_uppercase()
    );
    assert!(
        checks.insert((T::TYPE, T::VERSION), compare::<T>).is_none(),
        "duplicate payload: {name}"
    );
}

/// Requires a real Serde body decoder unless reconstruction needs the header.
fn register_body<T: SegmentPayload + DeserializeOwned + Serialize>(
    checks: &mut Checks,
    name: &str,
) {
    register::<T>(checks, name);
}

/// Registers both fixture families by their payloads' declared wire identities.
fn checks() -> (Checks, Checks) {
    let mut generated = Checks::new();
    let mut checks = Checks::new();
    macro_rules! payloads {
        (schema::layouts => $($name:ident)+) => {{
            $(register_body::<schema::layouts::$name>(&mut generated, stringify!($name));)+
        }};
        ($family:ident::$module:ident => $($name:ident)+) => {{
            $(register_body::<$family::$module::$name>(&mut checks, stringify!($name));)+
        }};
    }
    // These payloads retain provenance that a body deserializer cannot supply.
    register::<administration::envelope::Hisyn4>(&mut checks, "Hisyn4");
    register::<administration::feedback::Hirms2>(&mut checks, "Hirms2");
    register::<administration::profiles::Hikpv1>(&mut checks, "Hikpv1");
    register::<administration::profiles::Hishv3>(&mut checks, "Hishv3");
    payloads!(administration::envelope => Hnhbk3 Hnhbs1);
    payloads!(administration::feedback => Hirmg2);
    payloads!(administration::misc =>
        Hikim2 Hikom4 Hikoms4 Hkend1 Hkidn2 Hkkom4 Hksyn3 Hkvvb3
    );
    payloads!(administration::parameters =>
        Hibpa3 Hiupa4 Hiupd6
    );
    payloads!(administration::status =>
        Hipro4 Hipros4 Hklif1 Hkpro4
    );
    payloads!(business::baz =>
        Hibaz1
    );
    payloads!(business::binary =>
        Hikan6 Hikan7 Hikaz6 Hikaz7 Hivmk1
    );
    payloads!(business::eue =>
        Hieues2
    );
    payloads!(business::frd =>
        Hkfrd4
    );
    payloads!(business::kif =>
        Hikif4 Hikif5 Hikif6 Hikif7
    );
    payloads!(business::pks =>
        Hipkss1
    );
    payloads!(business::sal =>
        Hisal6 Hisal7 Hisal8 Hisals6 Hisals7 Hisals8 Hksal6 Hksal7 Hksal8
    );
    payloads!(business::settings =>
        Hikans6 Hikans7 Hikazs6 Hikazs7
    );
    payloads!(business::transactions =>
        Hibme1 Hibme2 Hibsa1 Hibse1 Hibse2 Hicdn1 Hicdu1 Hicme1 Hicsa1 Hicse1 Hicve1 Hidde1 Hiddn1
        Hiddu1 Hidmc1 Hidme1 Hidme2 Hidsa1 Hidsc1 Hidse1 Hidse2 Hippe1 Hkkan7 Hkkaz7 Hkkif3 Hkkif4
        Hkkif5 Hkkif6 Hkkif7 Hkuta1 Hkuta2
    );
    payloads!(catalog::parameters =>
        Hiadrs1 Hiapes1 Hiapns1 Hiazks2 Hibazs1 Hibbss1 Hibmbs1 Hibmls1 Hibvas1 Hibvbs1 Hibvds1
        Hiccss1 Hicmbs1 Hicmls1 Hicsbs1 Hicsls1 Hicubs1 Hicvas1 Hicvbs1 Hicves1 Hicvls1 Hidbss1
        Hidmbs1 Hidmls1 Hidsls1 Hiekbs1 Hiekps1 Hiekps2 Hifdbs3 Hifgas4 Hifgbs4 Hifgps4 Hifgws4
        Hifpbs2 Hifpws4 Hifras1 Hifrds2 Hifrls1 Hifrns1 Hiinfs4 Hikaus1 Hikaus2 Hikaus3 Hikdds1
        Hikias4 Hikifs2 Hikifs3 Hikifs4 Hikifs5 Hikifs6 Hikifs7 Hipbas1 Hipcrs1 Hipcrs2 Hipkas1
        Hipkas2 Hipkbs1 Hipkbs2 Hipnas1 Hipnls1 Hipvls2 Hipwas2 Hipwes2 Hiqtgs1 Hiszts1 Hitmvs3
        Hiutas1 Hivmks1 Hiweks1 Hiwpis3 Hiwpss3 Hizdls1
    );
    payloads!(catalog::retention =>
        Hicdls1 Hicsas1 Hicses1 Hidsbs1 Hifdls3 Hioans2 Hioans3 Hioans4 Hippls1 Hiwdus5 Hiwohs3
        Hiwsos3 Hiwsos4 Hiwsos5
    );
    payloads!(catalog::sepa =>
        Hkbse1 Hkbse2 Hkccs1 Hkcse1 Hkdsc1 Hkdse1 Hkdse2 Hkipz1
    );
    payloads!(catalog::turnover =>
        Hican1 Hicaz1 Hicazs1
    );
    payloads!(extensions::push =>
        Hiprb1 Hiprbs1 Hiprls1 Hipua1 Hipuas1 Hipur1 Hipurs1 Hkprb1 Hkprl1 Hkpua1 Hkpur1
    );
    payloads!(extensions::vop =>
        Hivoo1 Hkvoo1 Hkvpa1 Hkvpp1
    );
    payloads!(vop::parameters =>
        Hivoos1 Hivpas1 Hivpps1
    );
    payloads!(vop::result =>
        Hivpp1
    );
    payloads!(schema::layouts =>
        Hiaoms2 Hiape1 Hiapn1 Hiaubs6 Hiaubs7 Hiaubs8 Hiaubs9 Hiazk2 Hibbs1 Hibbs2 Hibbss2 Hibmb1
        Hibmes1 Hibmes2 Hibsas1 Hibses1 Hibses2 Hibsls1 Hibvb1 Hibves1 Hibvp1 Hibvps1 Hibvr1
        Hibvrs1 Hibvs1 Hibvss1 Hicans7 Hiccms1 Hicda1 Hicdas1 Hicdb1 Hicdbs1 Hicde1 Hicdes1
        Hicdns1 Hicdus1 Hicmb1 Hicmes1 Hicmus1 Hicsb1 Hicsb2 Hicsbs2 Hicsus1 Hictas1 Hictd1
        Hictds1 Hicub1 Hicums1 Hicvb1 Hidbs1 Hidbs2 Hidbss2 Hidda1 Hiddas1 Hiddb1 Hiddbs1 Hiddes1
        Hiddls1 Hiddns1 Hiddus1 Hidmb1 Hidmcs1 Hidmes1 Hidmes2 Hidsas1 Hidsb1 Hidscs1 Hidses1
        Hidses2 Hidsws1 Hidvk2 Hidvks2 Hieca1 Hiecas1 Hieka3 Hieka4 Hieka5 Hieka6 Hiekas3 Hiekas4
        Hiekas5 Hiekas6 Hiekb1 Hiekp1 Hiekp2 Hifda3 Hifdas3 Hifdb3 Hifdl3 Hifds3 Hifdss3 Hifga4
        Hifgb4 Hifgk3 Hifgks3 Hifgn4 Hifgns4 Hifgp4 Hifpb1 Hifpb2 Hifpbs1 Hifpo2 Hifpo3 Hifpos2
        Hifpos3 Hifra1 Hifrd2 Hifrd3 Hifrd4 Hifrds3 Hifrds4 Higams4 Hiinf4 Hiipe1 Hiipe2 Hiipes1
        Hiipes2 Hiipm1 Hiipm2 Hiipms1 Hiipms2 Hiips1 Hiipss1 Hiipz1 Hiipz2 Hiipzs1 Hiipzs2 Hiiss1
        Hiisss1 Hikaa1 Hikaa2 Hikaas1 Hikaas2 Hikass2 Hikau1 Hikau2 Hikau3 Hikdd1 Hikdms5 Hikia4
        Hikif2 Hikif3 Hinea2 Hineas2 Hinez2 Hinez3 Hinezs2 Hinezs3 Hioan2 Hioan3 Hioan4 Hipba1
        Hipkb1 Hipkb2 Hipks1 Hipna1 Hipof1 Hipofs1 Hipofs2 Hippb1 Hippbs1 Hippds1 Hippds2 Hippes1
        Hipvb1 Hipvb2 Hipvbs1 Hipvbs2 Hipvls1 Hipwas1 Hipwb1 Hipwb2 Hipwbs1 Hipwbs2 Hipwe1 Hipwe2
        Hipwes1 Hipwls1 Hisccs1 Hispa1 Hispas1 Hispas2 Hispas3 Hisrbs2 Hisrk2 Hisrks2 Hissr1
        Hissrs1 Hiszt1 Hiutas2 Hivdbs3 Hiwdu5 Hiwfo2 Hiwfo3 Hiwfos2 Hiwfos3 Hiwfp3 Hiwfps3 Hiwoa3
        Hiwoa4 Hiwoas3 Hiwoas4 Hiwoh3 Hiwpd6 Hiwpds6 Hiwph3 Hiwphs3 Hiwpi3 Hiwpk3 Hiwpks3 Hiwpo3
        Hiwpo4 Hiwpo5 Hiwpos3 Hiwpos4 Hiwpos5 Hiwpr3 Hiwprs3 Hiwps3 Hiwsd3 Hiwsd4 Hiwsd5 Hiwsds3
        Hiwsds4 Hiwsds5 Hiwso3 Hizdas1 Hizdfs1 Hkadr1 Hkaom2 Hkape1 Hkapn1 Hkaub6 Hkaub7 Hkaub8
        Hkaub9 Hkaup1 Hkazk2 Hkbaz1 Hkbbs1 Hkbbs2 Hkbmb1 Hkbme1 Hkbme2 Hkbml1 Hkbsa1 Hkbsl1 Hkbva1
        Hkbvb1 Hkbvd1 Hkbve1 Hkbvp1 Hkbvr1 Hkbvs1 Hkcan1 Hkcaz1 Hkccm1 Hkcda1 Hkcdb1 Hkcde1 Hkcdl1
        Hkcdn1 Hkcdu1 Hkcmb1 Hkcme1 Hkcml1 Hkcmu1 Hkcsa1 Hkcsb1 Hkcsb2 Hkcsl1 Hkcsu1 Hkcta1 Hkctd1
        Hkcub1 Hkcum1 Hkcva1 Hkcvb1 Hkcve1 Hkcvl1 Hkdbs1 Hkdbs2 Hkdda1 Hkddb1 Hkdde1 Hkddl1 Hkddn1
        Hkddu1 Hkdmb1 Hkdmc1 Hkdme1 Hkdme2 Hkdml1 Hkdsa1 Hkdsb1 Hkdsl1 Hkdsw1 Hkdvk2 Hkeca1 Hkeka3
        Hkeka4 Hkeka5 Hkeka6 Hkekb1 Hkekp1 Hkekp2 Hkeue2 Hkfda3 Hkfdb3 Hkfdl3 Hkfds3 Hkfga4 Hkfgb4
        Hkfgk3 Hkfgn4 Hkfgp4 Hkfgw4 Hkfpb1 Hkfpb2 Hkfpo2 Hkfpo3 Hkfpw4 Hkfra1 Hkfrd2 Hkfrd3 Hkfrl1
        Hkfrn1 Hkgam4 Hkinf4 Hkipe1 Hkipe2 Hkipm1 Hkipm2 Hkips1 Hkipz2 Hkiss1 Hkkaa1 Hkkaa2 Hkkan6
        Hkkas2 Hkkau1 Hkkau2 Hkkau3 Hkkaz6 Hkkdd1 Hkkdm5 Hkkia4 Hkkif2 Hknea2 Hknez2 Hknez3 Hkoan2
        Hkoan3 Hkoan4 Hkpba1 Hkpcr1 Hkpcr2 Hkpka1 Hkpka2 Hkpkb1 Hkpkb2 Hkpks1 Hkpna1 Hkpnl1 Hkpof1
        Hkppb1 Hkppd1 Hkppd2 Hkppe1 Hkppl1 Hkpvb1 Hkpvb2 Hkpvl1 Hkpvl2 Hkpwa1 Hkpwa2 Hkpwb1 Hkpwb2
        Hkpwe1 Hkpwe2 Hkpwl1 Hkqtg1 Hkscc1 Hkspa1 Hkspa2 Hkspa3 Hksrb2 Hksrk2 Hkssr1 Hkszt1 Hktmv3
        Hkvdb3 Hkvmk1 Hkwdu5 Hkwek1 Hkwfo2 Hkwfo3 Hkwfp3 Hkwoa3 Hkwoh3 Hkwpd6 Hkwph3 Hkwpi3 Hkwpk3
        Hkwpo3 Hkwpo4 Hkwpo5 Hkwpr3 Hkwps3 Hkwsd3 Hkwsd4 Hkwsd5 Hkwso3 Hkwso4 Hkwso5 Hkzda1 Hkzdf1
        Hkzdl1
    );
    payloads!(security::envelope =>
        Hnsha2 Hnshk4 Hnvsd1 Hnvsk3
    );
    payloads!(security::hbci =>
        Hicers1 Hiisa3 Hissp3 Hkisa3 Hksak3 Hkssp3
    );
    payloads!(security::legacy_mobile =>
        Himtas1 Himtas2 Himtfs1 Himtfs2 Himtrs1 Himtrs2 Hitmls1 Hkmta1 Hkmta2 Hkmtb1 Hkmtb2 Hkmtf1
        Hkmtf2 Hkmtr1 Hkmtr2 Hkmts1 Hkmts2 Hktml1
    );
    payloads!(security::legacy_params =>
        Hitans1 Hitans2 Hitans3 Hitans4 Hitans5
    );
    payloads!(security::legacy_tan =>
        Hitan1 Hitan2 Hitan3 Hitan4 Hitan5 Hktan1 Hktan2 Hktan3 Hktan4 Hktan5
    );
    payloads!(security::media =>
        Hihsi1 Hihsis1 Hitab1 Hitab2 Hitab3 Hitab4 Hitab5 Hitabs1 Hitabs2 Hitabs3 Hitabs4 Hitabs5
        Hkhsi1 Hktab1 Hktab2 Hktab3 Hktab4 Hktab5
    );
    payloads!(security::mobile =>
        Himtas3 Himtfs3 Himtrs3 Hitmls2 Hkmta3 Hkmtb3 Hkmtf3 Hkmtr3 Hkmts3 Hktml2
    );
    payloads!(security::params =>
        Hitans6 Hitans7
    );
    payloads!(security::pins =>
        Hipins1
    );
    payloads!(security::pintan =>
        Hipaes1 Hipsas1 Hipsps1 Hitaus1 Hitaus2 Hitaus3 Hitaz1 Hitaz2 Hitazs1 Hitazs2 Hitsys1
        Hkpae1 Hkpsa1 Hkpsp1 Hktau1 Hktau2 Hktau3 Hktaz1 Hktaz2 Hktsy1
    );
    payloads!(security::secoder =>
        Hiazs1 Hiazss1 Hiviss1 Hkazs1
    );
    payloads!(security::tan =>
        Hitan6 Hitan7 Hktan6 Hktan7
    );
    (checks, generated)
}

/// Crosses both codecs for every packet and fails on any unexercised pair.
fn exercise(checks: Checks, packets: impl Iterator<Item = &'static [u8]>, strict_reference: bool) {
    let mut seen = BTreeSet::new();
    let mut failures = Vec::new();
    for wire in packets {
        let segment = parsed(wire);
        let key = (segment.seg_type(), segment.version());
        let check = checks.get(&key).expect("fixture has a concrete payload");
        if let Err(stage) = check(&segment, wire, strict_reference) {
            failures.push((key.0.to_owned(), key.1, stage));
        }
        seen.insert((key.0.to_owned(), key.1));
    }
    assert!(failures.is_empty(), "codec mismatches: {failures:?}");
    assert_eq!(
        seen,
        checks.keys().map(|&(id, v)| (id.to_owned(), v)).collect(),
        "unexercised payloads"
    );
}

/// Exercises all dense and sparse generated packets, including reference policy.
#[test]
fn schema_parity() {
    let packets = include_str!("../tools/schema/smoke.txt")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(str::as_bytes);
    exercise(checks().1, packets, true);
}

/// Exercises one canonical legacy-suite packet per specialized wire layout.
#[test]
fn specialized_parity() {
    exercise(checks().0, fixtures::SPECIALIZED.iter().copied(), false);
}

/// Requires an exercised concrete payload for precisely the recognized pairs.
#[test]
fn recognized_layouts_have_versioned_segment_payloads() {
    let (specialized, schema) = checks();
    let pairs: BTreeSet<_> = specialized.keys().chain(schema.keys()).copied().collect();
    assert_eq!(
        pairs.len(),
        specialized.len() + schema.len(),
        "duplicate payload"
    );
    let expected: BTreeSet<_> = include_str!("../spec/segment-coverage.tsv")
        .lines()
        .skip(1)
        .filter_map(|row| {
            let mut fields = row.split('\t');
            let id = fields.next()?;
            let version = fields.next()?;
            (fields.next()? == "recognized")
                .then(|| (id, version.parse().expect("numeric version")))
        })
        .collect();
    assert!(
        expected == pairs,
        "missing: {:?}; unexpected: {:?}",
        expected.difference(&pairs),
        pairs.difference(&expected),
    );

    assert_eq!(pairs.len(), 715);
}
