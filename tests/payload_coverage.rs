//! Checks recognized wire identities against the public concrete payload types.

use std::collections::BTreeSet;

use finster::{
    administration, business, catalog, extensions, extensions::vop, schema, security,
    segments::SegmentPayload,
};

/// Verifies a concrete type's name and registers its declared wire identity.
fn register<T: SegmentPayload>(pairs: &mut BTreeSet<(&'static str, u16)>, name: &str) {
    assert_eq!(std::any::type_name::<T>().rsplit("::").next(), Some(name));
    assert_eq!(
        format!("{}{}", T::TYPE, T::VERSION),
        name.to_ascii_uppercase()
    );
    assert!(
        pairs.insert((T::TYPE, T::VERSION)),
        "duplicate payload: {name}"
    );
}

/// Requires exactly one correctly named public payload per recognized pair.
#[test]
fn recognized_layouts_have_versioned_segment_payloads() {
    let mut pairs = BTreeSet::new();
    macro_rules! payloads {
        ($family:ident::$module:ident => $($name:ident)+) => {{
            $(register::<$family::$module::$name>(&mut pairs, stringify!($name));)+
        }};
    }
    macro_rules! layout_names {
        ($($name:ident,)*) => { payloads!(schema::layouts => $($name)+) };
    }
    include!("payload_coverage/layout_names.rs");
    payloads!(administration::envelope => Hisyn4 Hnhbk3 Hnhbs1);
    payloads!(administration::feedback => Hirmg2 Hirms2);
    payloads!(administration::profiles => Hikpv1 Hishv3);
    payloads!(administration::misc =>
        Hikim2 Hikom4 Hikoms4 Hkend1 Hkidn2 Hkkom4 Hksyn3 Hkvvb3
    );
    payloads!(administration::parameters => Hibpa3 Hiupa4 Hiupd6);
    payloads!(administration::status => Hipro4 Hipros4 Hklif1 Hkpro4);
    payloads!(business::baz => Hibaz1);
    payloads!(business::binary => Hikan6 Hikan7 Hikaz6 Hikaz7 Hivmk1);
    payloads!(business::eue => Hieues2);
    payloads!(business::frd => Hkfrd4);
    payloads!(business::kif => Hikif4 Hikif5 Hikif6 Hikif7);
    payloads!(business::pks => Hipkss1);
    payloads!(business::sal => Hisal6 Hisal7 Hisal8 Hisals6 Hisals7 Hisals8 Hksal6 Hksal7 Hksal8);
    payloads!(business::settings => Hikans6 Hikans7 Hikazs6 Hikazs7);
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
    payloads!(catalog::sepa => Hkbse1 Hkbse2 Hkccs1 Hkcse1 Hkdsc1 Hkdse1 Hkdse2 Hkipz1);
    payloads!(catalog::turnover => Hican1 Hicaz1 Hicazs1);
    payloads!(extensions::push =>
        Hiprb1 Hiprbs1 Hiprls1 Hipua1 Hipuas1 Hipur1 Hipurs1 Hkprb1 Hkprl1 Hkpua1 Hkpur1
    );
    payloads!(extensions::vop => Hivoo1 Hkvoo1 Hkvpa1 Hkvpp1);
    payloads!(vop::parameters => Hivoos1 Hivpas1 Hivpps1);
    payloads!(vop::result => Hivpp1);
    payloads!(security::envelope => Hnsha2 Hnshk4 Hnvsd1 Hnvsk3);
    payloads!(security::hbci => Hicers1 Hiisa3 Hissp3 Hkisa3 Hksak3 Hkssp3);
    payloads!(security::legacy_mobile =>
        Himtas1 Himtas2 Himtfs1 Himtfs2 Himtrs1 Himtrs2 Hitmls1 Hkmta1 Hkmta2 Hkmtb1 Hkmtb2 Hkmtf1
        Hkmtf2 Hkmtr1 Hkmtr2 Hkmts1 Hkmts2 Hktml1
    );
    payloads!(security::legacy_params => Hitans1 Hitans2 Hitans3 Hitans4 Hitans5);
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
    payloads!(security::params => Hitans6 Hitans7);
    payloads!(security::pins => Hipins1);
    payloads!(security::pintan =>
        Hipaes1 Hipsas1 Hipsps1 Hitaus1 Hitaus2 Hitaus3 Hitaz1 Hitaz2 Hitazs1 Hitazs2 Hitsys1
        Hkpae1 Hkpsa1 Hkpsp1 Hktau1 Hktau2 Hktau3 Hktaz1 Hktaz2 Hktsy1
    );
    payloads!(security::secoder => Hiazs1 Hiazss1 Hiviss1 Hkazs1);
    payloads!(security::tan => Hitan6 Hitan7 Hktan6 Hktan7);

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
        expected.difference(&pairs).collect::<Vec<_>>(),
        pairs.difference(&expected).collect::<Vec<_>>(),
    );
    assert_eq!(pairs.len(), 715);
}
