//! Typed segment definitions for FinTS message construction.
//!
//! This module provides strongly-typed representations of FinTS segments with serialization
//! support. Segments convert to [`RawSegment`](crate::wire::RawSegment) via their `to_raw()`
//! method, which can then be serialized to wire format.

pub mod deg;
pub mod envelope;
pub mod security;
