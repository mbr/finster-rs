//! Differential checks for the three common job parameter groups.

use finster::{
    field::job::{JobParameters, SecurityClass},
    parse_message,
    serde::{de::from_body, ser::to_body},
    wire::{ParsedSegment, writer::MessageWriter},
};

/// Parses a synthetic segment containing the supplied body groups.
fn segment(body: &str) -> ParsedSegment {
    let wire = format!("HITEST:1:1{body}'");
    parse_message(wire.as_bytes())
        .expect("valid fixture")
        .remove(0)
}

/// Both codecs retain the individual groups, including zero and upper bounds.
#[test]
fn job_parameters_parity() {
    for (max, signatures, class, literal) in [
        (0, 0, SecurityClass::NoService, "+0+0+0"),
        (9, 1, SecurityClass::Authentication, "+9+1+1"),
        (10, 2, SecurityClass::AdvancedSignature, "+10+2+2"),
        (100, 0, SecurityClass::AdvancedNonRepudiation, "+100+0+3"),
        (999, 3, SecurityClass::CertifiedNonRepudiation, "+999+3+4"),
    ] {
        let job = JobParameters::new(max, signatures, class).expect("valid limits");
        let mut legacy = Vec::new();
        job.write(
            &mut MessageWriter::new(&mut legacy)
                .segment("HITEST", 1, 1)
                .expect("valid header"),
        );
        assert_eq!(legacy, format!("HITEST:1:1{literal}'").as_bytes());
        assert_eq!(to_body(&job).expect("encode job"), literal.as_bytes());
        let parsed = segment(literal);
        assert_eq!(JobParameters::read(&parsed), Ok(job));
        assert_eq!(from_body::<JobParameters>(&parsed), Ok(job));
    }
}

/// Neither decoder accepts invalid values, shapes, or binary impostors.
#[test]
fn malformed_job_parameters() {
    for body in [
        "",
        "+1",
        "+1+0",
        "++0+0",
        "+1++0",
        "+1+0+",
        "+01+0+0",
        "+1000+0+0",
        "+65536+0+0",
        "+-1+0+0",
        "+x+0+0",
        "+1+00+0",
        "+1+4+0",
        "+1+-1+0",
        "+1+0+00",
        "+1+0+5",
        "+1+0+x",
        "+1:+0+0",
        "+1+0:+0",
        "+1+0+0:",
        "+1:0:0",
        "+@1@1+0+0",
        "+1+@1@0+0",
        "+1+0+@1@0",
    ] {
        let parsed = segment(body);
        assert!(
            JobParameters::read(&parsed).is_err(),
            "legacy accepted {body}"
        );
        assert!(
            from_body::<JobParameters>(&parsed).is_err(),
            "Serde accepted {body}"
        );
    }
}

/// Only the legacy prefix reader leaves extra groups for a job-specific suffix.
#[test]
fn standalone_body_rejects_suffix() {
    let parsed = segment("+1+0+0+suffix");
    assert_eq!(
        JobParameters::read(&parsed),
        JobParameters::new(1, 0, SecurityClass::NoService)
    );
    assert!(from_body::<JobParameters>(&parsed).is_err());
}

/// Security classes occupy one scalar even without surrounding job parameters.
#[test]
fn security_class_scalar_parity() {
    for code in ["0", "1", "2", "3", "4"] {
        let class: SecurityClass = code.parse().expect("defined class");
        let body = format!("+{code}");
        assert_eq!(to_body(&class).expect("encode class"), body.as_bytes());
        assert_eq!(from_body::<SecurityClass>(&segment(&body)), Ok(class));
    }
    for code in ["", "00", "5", "-1", "x"] {
        assert!(code.parse::<SecurityClass>().is_err());
        assert!(from_body::<SecurityClass>(&segment(&format!("+{code}"))).is_err());
    }
    for body in ["+@1@0", "+0:1", "+0+1"] {
        assert!(from_body::<SecurityClass>(&segment(body)).is_err());
    }
}
