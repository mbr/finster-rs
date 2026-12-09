//! Archived two-step TAN messages from PIN/TAN E.1.1 through E.1.5.
//! These codecs do not evaluate requirements conditional on bank parameters.

use super::{SecurityError, tan::Account};

pub(crate) mod body;
