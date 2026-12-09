//! Wire checks for the three common job parameter groups.

use finster::{
    administration::misc::Hikoms4,
    field::job::{JobParameters, SecurityClass},
    parse_message,
    serde::{de::from_body, ser::to_body},
    wire::{ParsedSegment, writer::MessageWriter},
};

/// Parses a communication parameters fixture with the supplied groups.
fn segment(body: &str) -> ParsedSegment {
    let wire = format!("HIKOMS:11:4:5{body}'");
    parse_message(wire.as_bytes())
        .expect("valid fixture")
        .remove(0)
}

/// Each parameter occupies a scalar group, including zero and upper bounds.
#[test]
fn job_parameters_wire_shape() {
    for (max, signatures, class, literal) in [
        (0, 0, SecurityClass::NoService, "+0+0+0"),
        (9, 1, SecurityClass::Authentication, "+9+1+1"),
        (10, 2, SecurityClass::AdvancedSignature, "+10+2+2"),
        (100, 0, SecurityClass::AdvancedNonRepudiation, "+100+0+3"),
        (999, 3, SecurityClass::CertifiedNonRepudiation, "+999+3+4"),
    ] {
        let job = JobParameters::new(max, signatures, class).expect("valid limits");
        let params = Hikoms4 { job };
        let mut wire = Vec::new();
        MessageWriter::new(&mut wire)
            .write_payload(11, Some(5), &params)
            .expect("write parameters");
        assert_eq!(wire, format!("HIKOMS:11:4:5{literal}'").as_bytes());
        assert_eq!(
            segment(literal).decode_as::<Hikoms4>().expect("parameters"),
            params
        );
    }
}

/// Rejects invalid values, shapes, and binary impostors.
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
        "+1+0+0+suffix",
    ] {
        assert!(segment(body).decode_as::<Hikoms4>().is_err());
    }
}

/// Security classes occupy one scalar even without surrounding job parameters.
#[test]
fn security_class_scalar_shape() {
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
