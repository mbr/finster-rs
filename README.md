# finster

A [FinTS 3.0](https://www.fints.org/) client for Rust. FinTS is a protocol used by German banks for programmatic account access.

## Command line

```sh
finster personal.toml sync                 # once per bank login and installation
finster personal.toml accounts
finster personal.toml transactions export ./exports/personal
```

Install the binary with `cargo install --path . --locked`, or use `cargo run --` in place of `finster`. The first argument is always a TOML file for one bank login; there is no default config or export directory. Keep it outside version control and readable only by you (e.g. `chmod 600 personal.toml`). Use strings for every field, including the PIN:

```toml
endpoint = "https://bank.example/fints"
bank_code = "12345678"
user_id = "your-login"
pin = "your-pin"
# tan_medium = "exact registered device name"
```

Start without a `system_id` field and run `finster personal.toml sync`. It requests an ID from the bank, closes the synchronization dialog, and prints one TOML assignment on stdout. Paste that line into the same config. Do not redirect stdout onto the config with `>`: the shell would truncate your credentials. Finster never rewrites the config or stores a separate cache.

`accounts` and `transactions export` require the configured ID and never register a replacement. If the bank invalidates the ID, explicitly remove its line and run `sync` again. Reusing an ID does not waive bank approval requirements.

`accounts` prints accounts and booked balances to stdout. `transactions export` requests all available booked history, not just new entries. It writes the bank's original ISO 20022 `camt.052` XML documents without conversion or overwriting earlier files. It does not convert MT940 to XML. The CLI never prompts. If the bank permits automatic status checks, the CLI prints the challenge to stderr and waits for the bank's response. Verify the request in your banking app before approving it. If the bank requires a TAN or a manual status check, the command exits with an error instead.

## Getting account balances

For a login that doesn't require user input:

```rust
use std::error::Error;

use finster::{client::{Client, login::LoginStep}, dialog::DialogConfig, transport::https::HttpsTransport};

async fn print_balances(endpoint: &str, config: DialogConfig) -> Result<(), Box<dyn Error>> {
    let mut client = Client::new(HttpsTransport::new(endpoint)?, config);
    if !matches!(client.login().await?, LoginStep::Ready) {
        return Err("login requires user interaction".into());
    }

    let accounts: Vec<_> = client.accounts().map(|(id, _)| *id).collect();
    for id in accounts {
        let balance = client.balance(&id).await?;
        println!("{}: {}", balance.product, balance.booked);
    }

    client.close().await?;
    Ok(())
}
```

To run the [balance example](examples/hello.rs), copy the repository's [example configuration](https://github.com/mbr/finster-rs/blob/master/examples/credentials.json.example) to the ignored `examples/credentials.json` and fill in `endpoint` (FinTS HTTPS URL), `bank_code` (BLZ), `user_id`, and `pin` as strings:

```sh
cargo run --example hello < examples/credentials.json
```

The examples accept JSON credentials on stdin and use the same noninteractive approval policy as the CLI. If your bank needs a device choice, set `tan_medium` to the exact registered name. Selecting a device does not approve an order.

To list the documents and booked transactions your bank makes available over FinTS, run the [activity example](examples/activity/main.rs):

```sh
cargo run --example activity < examples/credentials.json
```

Pass `-- mailbox` or `-- history` after `activity` to run just one enquiry. The mailbox enquiry lists metadata without opening documents or acknowledging receipt. A bank may offer PDFs in its online banking portal but not over FinTS. The history enquiry requests all available bookings without advancing the bank's new-transactions marker. It prints private transaction details to stdout, along with the advertised retention period and the dates actually returned.

The client uses HTTPS by default. See [client coverage](https://github.com/mbr/finster-rs/blob/master/docs/client-coverage.md) for supported operations and their limits. The wire parser, serializer, and segment types can also be used without the client.

Some banks also send settings from the older [HBCI 2.2 PIN/TAN extension](https://github.com/mbr/finster-rs/blob/master/spec/extensions/hbci22-pintan/README.md). The wire codec supports all 16 segment types from that extension under `segments::extensions::hbci22_pintan`: `dk` for customer requests and `di` for bank replies and settings. For example, use `segment.decode_as::<di::Dipins1>()` to read the legacy TAN rules. These are segment types only; the client does not open HBCI 2.2 dialogs or offer PIN/TAN management methods for them.

## Will it work with my bank?

It depends. FinTS 3.0 is a large specification, and parts of it contradict each other. Implementing and refining most of this library used about half a month's worth of tokens on a maxed-out AI subscription.

FinTS 3.0 uses its own wire format: each message is a sequence of numbered segments with fields separated by delimiters. FinTS 4.0 uses XML instead. The distinction can blur at the field level: we've seen a bank send `1040` (updated bank parameters), a return code the catalogue lists for FinTS 4, inside an otherwise ordinary FinTS 3.0 reply. That's a FinTS 4 code, not an XML message, and it doesn't switch the dialog to FinTS 4.

Banks don't always follow the spec either. For example, a bank can negotiate two-step authentication and then label its reply as one-step. Finster tolerates that particular mismatch and emits a `tracing::warn!` without changing the authentication method.

## Tracing

The library emits `tracing` events but does not install a subscriber. The `hello` example writes Finster diagnostics to stderr; its normal stdout still contains account information. The development shell defaults `RUST_LOG` to `info` unless already set.

- `RUST_LOG=finster=info` reports successful login and business jobs, not each protocol exchange.
- `RUST_LOG=finster=debug` adds structural diagnostics such as message sizes, segment counts and protocol stages, not PINs, account records, feedback text or message bodies. To narrow the output, use e.g. `RUST_LOG=finster=info,finster::dialog=debug` or `RUST_LOG=finster::transport=debug`. Prefer crate-specific filters in other applications; dependencies have their own logging policies.

**Raw tracing discloses secrets.** `FINSTER_TRACE_RAW=1 RUST_LOG=finster::raw=trace` enables complete client requests and replies, including those that fail protocol parsing. `wire_base64` is reversible encoding, not encryption or redaction: it can contain PINs, TANs, account identifiers and financial records. Neither switch alone is enough. Prefer synthetic traffic; do not send raw output to shared terminals, log collectors or bug reports. Unset `FINSTER_TRACE_RAW` after debugging.

The crate owes a lot to [python-fints](https://python-fints.readthedocs.io/), which served as the primary reference for understanding the protocol.

## License

Finster's own code is available under either the [MIT License](LICENSE-MIT) or the [Apache License, Version 2.0](LICENSE-APACHE), at your option.

The repository retains third-party specifications under `spec/`. They are not covered by Finster's dual license and are not included in the crate. See the [specification notices](https://github.com/mbr/finster-rs/blob/master/spec/README.md) for their sources and terms.
