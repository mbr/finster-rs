//! Standing order response checks beyond common pagination.

use crate::{client::Error, dialog::request::ResponseSegments};

/// Refuses a partial SEPA inventory or an unexplained missing result.
pub(super) fn check(page: &ResponseSegments, more: bool) -> Result<(), Error> {
    if page.codes.iter().any(|c| c.message.code() == "3041") {
        return Err(Error::Unsupported(
            "additional non-SEPA standing order inventory",
        ));
    }
    if page.codes.iter().any(|c| {
        !matches!(
            c.message.code(),
            "0010" | "0020" | "3010" | "3040" | "3042" | "3043"
        )
    }) {
        return Err(Error::Protocol(
            "unrecognized standing order inventory disposition",
        ));
    }
    let empty = page.codes.iter().any(|c| c.message.code() == "3010");
    if empty != page.data.is_empty() || (empty && more) {
        return Err(Error::Protocol("inconsistent standing order inventory"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::check;
    use crate::dialog::request::{ResponseCode, ResponseSegments};

    #[test]
    fn refuses_silent_empty_or_incomplete_inventory() {
        let mut page = ResponseSegments {
            codes: vec![],
            data: vec![],
        };
        assert!(check(&page, false).is_err());
        page.codes
            .push(ResponseCode::new("3010".into(), "empty".into()));
        assert!(check(&page, false).is_ok());
        assert!(check(&page, true).is_err());
        page.codes
            .push(ResponseCode::new("3041".into(), "more".into()));
        assert!(check(&page, false).is_err());
    }
}
