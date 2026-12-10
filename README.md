# finster

A [FinTS 3.0](https://www.fints.org/) client for Rust. FinTS is a protocol used by German banks for programmatic account access.

## Getting account balances

```rust
use std::error::Error;

use finster::{client::Client, dialog::DialogConfig, transport::https::HttpsTransport};

async fn print_balances(endpoint: &str, config: DialogConfig) -> Result<(), Box<dyn Error>> {
    let mut client = Client::new(HttpsTransport::new(endpoint)?, config);
    client.login().await?;

    let accounts: Vec<_> = client.accounts().map(|(id, _)| *id).collect();
    for id in accounts {
        let balance = client.balance(&id).await?;
        println!("{}: {}", balance.product, balance.booked);
    }

    client.close().await?;
    Ok(())
}
```

To run the [complete example](examples/hello.rs) against your bank:

```sh
cargo run --example hello < examples/credentials.json
```

Use `examples/credentials.json.example` as the template for `examples/credentials.json`, which Git ignores. The required fields are `endpoint` (the bank's FinTS HTTPS URL), `bank_code` (BLZ), `user_id`, and `pin`, all strings. If you have several registered TAN devices, you can also set `tan_medium` to the bank's name for the device. Selecting a device is not approval: this example stops if the bank requires a TAN or app confirmation. In your own application, use `login_with` to supply your registered FinTS product ID and version.

The client uses HTTPS by default. See [client coverage](docs/client-coverage.md) for supported operations and their limits. The wire parser, serializer, and segment types can also be used without the client.

## Tracing

The library emits `tracing` events but does not install a subscriber. The `hello` example writes Finster diagnostics to stderr; its normal stdout still contains account information. The development shell defaults `RUST_LOG` to `info` unless already set.

- `RUST_LOG=finster=info` reports successful login and business jobs, not each protocol exchange.
- `RUST_LOG=finster=debug` adds structural diagnostics such as message sizes, segment counts and protocol stages, not PINs, account records, feedback text or message bodies. To narrow the output, use e.g. `RUST_LOG=finster=info,finster::dialog=debug` or `RUST_LOG=finster::transport=debug`. Prefer crate-specific filters in other applications; dependencies have their own logging policies.

**Raw tracing discloses secrets.** `FINSTER_TRACE_RAW=1 RUST_LOG=finster::raw=trace` enables complete client requests and replies, including those that fail protocol parsing. `wire_base64` is reversible encoding, not encryption or redaction: it can contain PINs, TANs, account identifiers and financial records. Neither switch alone is enough. Prefer synthetic traffic; do not send raw output to shared terminals, log collectors or bug reports. Unset `FINSTER_TRACE_RAW` after debugging.

The crate owes a lot to [python-fints](https://python-fints.readthedocs.io/), which served as the primary reference for understanding the protocol. The FinTS 3.0 specification documents are included in [`spec/`](spec/); see [`spec/README.md`](spec/README.md) for details and license terms.
