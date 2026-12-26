//! Maps envelope headers and their algorithm parameters to physical FinTS groups.

use sec::Secret;

use super::{
    encryption::EncryptionAlgorithm,
    fields::Certificate,
    policy::{self, PinSystemId},
    signature::{HashAlgorithm, SignatureAlgorithm},
    values::{binary, bytes, num, string, text},
};
use crate::{
    segments::{
        hn::{Hnshk4, Hnvsk3},
        shared::control_reference,
    },
    serde::{
        Error,
        value::{Body, Element, Group},
    },
};

/// Maximum size of the transmitted encryption key parameter.
const KEY_LIMIT: usize = 512;

/// Separates the mandatory groups from the optional certificate slot.
fn split<const N: usize>(Body(mut groups): Body) -> Result<([Group; N], Option<Group>), Error> {
    let certificate = if groups.len() == N + 1 {
        groups.pop()
    } else {
        None
    };
    Ok((
        groups
            .try_into()
            .map_err(|_| Error::Invalid("header group count"))?,
        certificate,
    ))
}

/// Reads the only element of a required scalar group.
fn scalar(group: &Group, width: usize) -> Result<&str, Error> {
    let [element] = group.0.as_slice() else {
        return Err(Error::Invalid("header scalar"));
    };
    string(element, width)
}

/// Checks the control reference shared by signature headers and trailers.
fn check_reference(value: &str) -> Result<(), Error> {
    control_reference(value)
        .map(|_| ())
        .map_err(|_| Error::Invalid("control reference"))
}

impl TryFrom<&HashAlgorithm> for Group {
    type Error = Error;

    fn try_from(hash: &HashAlgorithm) -> Result<Self, Error> {
        Ok(Self(vec![
            text(&hash.usage, 3)?,
            text(&hash.algorithm, 3)?,
            text(&hash.parameter_name, 3)?,
        ]))
    }
}

impl TryFrom<Group> for HashAlgorithm {
    type Error = Error;

    fn try_from(group: Group) -> Result<Self, Error> {
        let (usage, algorithm, parameter) = match group.0.as_slice() {
            [u, a, p] | [u, a, p, Element::Omitted] => (u, a, p),
            _ => return Err(Error::Invalid("hash algorithm")),
        };
        Ok(Self {
            usage: string(usage, 3)?.into(),
            algorithm: string(algorithm, 3)?.into(),
            parameter_name: string(parameter, 3)?.into(),
        })
    }
}

impl TryFrom<&SignatureAlgorithm> for Group {
    type Error = Error;

    fn try_from(signature: &SignatureAlgorithm) -> Result<Self, Error> {
        Ok(Self(vec![
            text(&signature.usage, 3)?,
            text(&signature.algorithm, 3)?,
            text(&signature.mode, 3)?,
        ]))
    }
}

impl TryFrom<Group> for SignatureAlgorithm {
    type Error = Error;

    fn try_from(group: Group) -> Result<Self, Error> {
        let [usage, algorithm, mode] = group.0.as_slice() else {
            return Err(Error::Invalid("signature algorithm"));
        };
        Ok(Self {
            usage: string(usage, 3)?.into(),
            algorithm: string(algorithm, 3)?.into(),
            mode: string(mode, 3)?.into(),
        })
    }
}

impl TryFrom<&EncryptionAlgorithm> for Group {
    type Error = Error;

    fn try_from(algorithm: &EncryptionAlgorithm) -> Result<Self, Error> {
        Ok(Self(vec![
            text(&algorithm.usage, 3)?,
            text(&algorithm.mode, 3)?,
            text(&algorithm.cipher, 3)?,
            bytes(algorithm.key.reveal(), KEY_LIMIT)?,
            text(&algorithm.key_parameter_id, 3)?,
            text(&algorithm.iv_parameter_id, 3)?,
        ]))
    }
}

impl TryFrom<Group> for EncryptionAlgorithm {
    type Error = Error;

    fn try_from(group: Group) -> Result<Self, Error> {
        let [usage, mode, cipher, key, key_id, iv_id] = group.0.as_slice() else {
            return Err(Error::Invalid("encryption algorithm"));
        };
        Ok(Self {
            usage: string(usage, 3)?.into(),
            mode: string(mode, 3)?.into(),
            cipher: string(cipher, 3)?.into(),
            key: Secret::new(binary(key, KEY_LIMIT)?.to_vec()),
            key_parameter_id: string(key_id, 3)?.into(),
            iv_parameter_id: string(iv_id, 3)?.into(),
        })
    }
}

impl TryFrom<&Hnshk4> for Body {
    type Error = Error;

    fn try_from(h: &Hnshk4) -> Result<Self, Error> {
        policy::signature(h).map_err(|_| Error::Invalid("signature header policy"))?;
        check_reference(&h.control_reference)?;
        if h.reference_number >= 10_000_000_000_000_000 {
            return Err(Error::Invalid("signature counter"));
        }
        let mut groups = vec![
            (&h.profile).try_into()?,
            Group(vec![text(&h.function, 3)?]),
            Group(vec![text(&h.control_reference, 14)?]),
            Group(vec![num(1)]),
            Group(vec![text(&h.role, 3)?]),
            (&h.identification).try_into()?,
            Group(vec![num(h.reference_number)]),
            (&h.timestamp).try_into()?,
            (&h.hash).try_into()?,
            (&h.signature).try_into()?,
            (&h.key_name).try_into()?,
        ];
        if let Some(cert) = &h.certificate {
            groups.push(cert.try_into()?);
        }
        Ok(Self(groups))
    }
}

impl TryFrom<Body> for Hnshk4 {
    type Error = Error;

    fn try_from(body: Body) -> Result<Self, Error> {
        let (
            [
                profile,
                function,
                reference,
                area,
                role,
                identification,
                counter,
                timestamp,
                hash,
                signature,
                key,
            ],
            certificate,
        ) = split::<11>(body)?;
        if scalar(&area, 1)? != "1" {
            return Err(Error::Invalid("signature area"));
        }
        let reference = scalar(&reference, 14)?;
        check_reference(reference)?;
        let counter = scalar(&counter, 16)?;
        if !counter.bytes().all(|c| c.is_ascii_digit())
            || (counter.len() > 1 && counter.starts_with('0'))
        {
            return Err(Error::Invalid("signature counter"));
        }
        let h = Self {
            profile: profile.try_into()?,
            function: scalar(&function, 3)?.into(),
            control_reference: reference.into(),
            role: scalar(&role, 3)?.into(),
            identification: identification.try_into()?,
            reference_number: counter
                .parse()
                .map_err(|_| Error::Invalid("signature counter"))?,
            timestamp: timestamp.try_into()?,
            hash: hash.try_into()?,
            signature: signature.try_into()?,
            key_name: key.try_into()?,
            certificate: certificate
                .filter(|g| !g.0.is_empty())
                .map(Certificate::try_from)
                .transpose()?,
        };
        policy::signature(&h).map_err(|_| Error::Invalid("signature header policy"))?;
        Ok(h)
    }
}

impl TryFrom<&Hnvsk3> for Body {
    type Error = Error;

    fn try_from(h: &Hnvsk3) -> Result<Self, Error> {
        policy::encryption(h, PinSystemId::Required)
            .map_err(|_| Error::Invalid("encryption header policy"))?;
        let mut groups = vec![
            (&h.profile).try_into()?,
            Group(vec![text(&h.function, 3)?]),
            Group(vec![text(&h.role, 3)?]),
            (&h.identification).try_into()?,
            (&h.timestamp).try_into()?,
            (&h.algorithm).try_into()?,
            (&h.key_name).try_into()?,
            Group(vec![text(&h.compression, 3)?]),
        ];
        if let Some(cert) = &h.certificate {
            groups.push(cert.try_into()?);
        }
        Ok(Self(groups))
    }
}

impl TryFrom<Body> for Hnvsk3 {
    type Error = Error;

    fn try_from(body: Body) -> Result<Self, Error> {
        let (
            [
                profile,
                function,
                role,
                identification,
                timestamp,
                algorithm,
                key,
                compression,
            ],
            certificate,
        ) = split::<8>(body)?;
        let h = Self {
            profile: profile.try_into()?,
            function: scalar(&function, 3)?.into(),
            role: scalar(&role, 3)?.into(),
            identification: identification.try_into()?,
            timestamp: timestamp.try_into()?,
            algorithm: algorithm.try_into()?,
            key_name: key.try_into()?,
            compression: scalar(&compression, 3)?.into(),
            certificate: certificate.map(Certificate::try_from).transpose()?,
        };
        policy::encryption(&h, PinSystemId::OptionalForReceiver)
            .map_err(|_| Error::Invalid("encryption header policy"))?;
        Ok(h)
    }
}
