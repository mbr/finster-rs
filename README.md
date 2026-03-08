# finster

A sans-io [FinTS 3.0](https://www.fints.org/) library for Rust. FinTS is a protocol used by German banks for programmatic account access. The crate owes a lot to [python-fints](https://python-fints.readthedocs.io/), which served as the primary reference for understanding the protocol.

**Note:** This implementation focuses on the PIN/TAN authentication path for read-only operations. Many enums contain an `Unknown` variant to handle bank responses; these typically represent spec-defined values that are not yet implemented rather than truly unknown data.

## Features

**Wire format** - Parser and serializer for the FinTS wire format, handling the segment/DEG/DE hierarchy, escape sequences, and binary data.

**Segment types** - Typed representations of core segments: message envelope (`HNHBK`, `HNHBS`), security wrapper (`HNVSK`, `HNVSD`, `HNSHK`, `HNSHA`), and response messages (`HIRMS`).

**Sans-io design** - The core library performs no I/O. It transforms bytes to structured data and back, leaving HTTP transport to the caller. This enables use with `reqwest`, `ureq`, WASM `fetch`, or any other HTTP client.

## Usage

```rust
use finster::parse_message;

// Parse a message header segment (HNHBK version 3).
let raw = b"HNHBK:1:3+000000000123+300+dialogid+1'";
let segments = parse_message(raw).expect("failed to parse raw message");

let header = &segments[0];
assert_eq!(header.seg_type(), "HNHBK");
assert_eq!(header.version(), 3);
```

## Planned

- Dialog state machine with message sequencing
- Account statement retrieval (`HKKAZ`/`HIKAZ`) with MT940 parsing
- Optional `reqwest` integration behind a feature flag
- Two-step TAN authentication

## References

The FinTS 3.0 specification documents are included in the [`spec/`](spec/) directory. See [`spec/README.md`](spec/README.md) for details and license terms.
