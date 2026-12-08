//! Cross-checks simple parameter layouts against Formals and GV chapter C.

use finster::{
    catalog::{
        CatalogError,
        bpd::CommonParameters,
        parameters::{HikifsV2, Parameters},
    },
    parse_message,
};

/// Dispatches one parsed segment without relying on the typed encoder.
fn decode(wire: &[u8]) -> Result<Option<Parameters>, CatalogError> {
    Parameters::decode(&parse_message(wire).expect("valid wire grammar")[0])
}

#[test]
fn decodes_formals_example_with_reference() {
    let wire = b"HIKIFS:14:2:5+1+2+1'";
    let expected = Parameters::HikifsV2(HikifsV2 {
        common: CommonParameters {
            max_orders: 1,
            min_signatures: 2,
            security_class: 1,
        },
    });
    assert_eq!(decode(wire), Ok(Some(expected)));
    assert_eq!(
        expected.encode(14, Some(5)).expect("valid parameters"),
        wire
    );
}

#[test]
fn complete_common_only_layouts_reject_an_extra_group() {
    // Independently enumerated from four-row HKVVB-referenced GV PDF tables.
    let layouts = "HIADRS1 HIAPES1 HIAZKS2 HIBMLS1 HIBVBS1 HIBVDS1 HICCSS1 HICMLS1 HICVAS1 HICVES1 HIDMLS1 HIFDBS3 HIFGBS4 HIFGPS4 HIFGWS4 HIFPWS4 HIFRAS1 HIFRDS2 HIFRLS1 HIFRNS1 HIINFS4 HIKAUS1 HIKAUS2 HIKAUS3 HIKDDS1 HIKIAS4 HIKIFS2 HIKIFS3 HIPBAS1 HIPCRS1 HIPCRS2 HIQTGS1 HISZTS1 HITMVS3 HIZDLS1";
    for key in layouts.split_ascii_whitespace() {
        let (id, version) = key.split_at(6);
        let body = format!("{id}:1:{version}:2+999+3+4");
        let wire = format!("{body}'");
        let p = decode(wire.as_bytes())
            .expect("valid limits")
            .expect("verified layout");
        assert_eq!(p.encode(1, Some(2)).expect("valid header"), wire.as_bytes());
        assert_eq!(p.encode(1, None), Err(CatalogError), "{key}");
        let missing = format!("{id}:1:{version}+999+3+4'");
        assert_eq!(decode(missing.as_bytes()), Err(CatalogError), "{key}");
        assert_eq!(decode(format!("{body}+'").as_bytes()), Err(CatalogError));
    }
}

#[test]
fn rejects_numeric_shape_domain_and_encoding_errors() {
    for body in [
        "1+2", "1+2+", "1+2+5", "1+4+1", "01+2+1", "1000+0+1", "@1@1+2+1", "1+2:0+1", "1+2+A",
    ] {
        assert_eq!(
            decode(format!("HIKIFS:1:2:5+{body}'").as_bytes()),
            Err(CatalogError)
        );
    }
    let invalid = Parameters::HikifsV2(HikifsV2 {
        common: CommonParameters {
            max_orders: 1000,
            min_signatures: 0,
            security_class: 0,
        },
    });
    assert_eq!(invalid.encode(1, Some(5)), Err(CatalogError));
    assert_eq!(decode(b"HIKIFS:1:99+1+2+1'"), Ok(None));
    assert_eq!(decode(b"HISALS:1:6+1+2+1'"), Ok(None));
}
