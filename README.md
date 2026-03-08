# finster

A sans-io [FinTS 3.0](https://www.hbci-zka.de/spec/3_0.htm) library for Rust.

## Motivation

There is no actively maintained Rust implementation of FinTS, the protocol used by German banks for programmatic account access. This crate aims to fill that gap with a clean, IO-free core that works with any HTTP client or async runtime. The design is heavily inspired by [python-fints](https://python-fints.readthedocs.io/), which served as the primary reference for understanding the protocol.

## Features

**Wire format** - Parser and serializer for the FinTS wire format, handling the segment/DEG/DE hierarchy, escape sequences, and binary data.

**Segment types** - Typed representations of core segments: message envelope (`HNHBK`, `HNHBS`), security wrapper (`HNVSK`, `HNVSD`, `HNSHK`, `HNSHA`), and response messages (`HIRMS`).

**Sans-io design** - The core library performs no I/O. It transforms bytes to structured data and back, leaving HTTP transport to the caller. This enables use with `reqwest`, `ureq`, WASM `fetch`, or any other HTTP client.

## Usage

```rust
use finster::parse_message;

let raw = b"HNHBK:1:3+000000000123+300+dialogid+1'";
let segments = parse_message(raw)?;
```

## Planned

- Dialog state machine with message sequencing
- Account statement retrieval (`HKKAZ`/`HIKAZ`) with MT940 parsing
- Optional `reqwest` integration behind a feature flag
- Two-step TAN authentication
