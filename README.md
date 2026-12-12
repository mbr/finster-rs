# finster

Finster is a [FinTS 3.0](https://www.fints.org/) codec for Rust. It uses Serde to encode and decode FinTS segments without doing any I/O. You can use it to write a client or a server.

Finster ships with a small HTTPS client and a CLI for checking balances and exporting booked transactions as `camt.052` XML.

## Quick start

Install with `cargo install finster --locked`. Create a private `personal.toml` (`chmod 600 personal.toml`) using your bank's FinTS endpoint and login:

```toml
endpoint = "https://bank.example/fints"
bank_code = "12345678"
user_id = "your-login"
pin = "your-pin"
# tan_medium = "exact registered device name"
```

Run `finster personal.toml sync` once. Paste the `system_id = "..."` it prints into `personal.toml`. Then run:

```sh
finster personal.toml accounts
finster personal.toml transactions export ./exports
```

The CLI never prompts. If your bank requests app approval, verify the request in your banking app. Banks that require a typed TAN or manual status check need an interactive client.

## Client API

The client uses the typestate pattern: each single-use continuation holds `&mut Client` and exposes only the actions valid at that step. Dropping it poisons the client without cancelling the order. `cancel()` is available only when the bank supports cancellation.

## Will it work with my bank?

It depends. FinTS 3.0 is a large specification, and parts of it contradict each other. Implementing and refining most of this library used about half a month's worth of tokens on a maxed-out AI subscription.

FinTS 3.0 uses its own wire format: each message is a sequence of numbered segments with fields separated by delimiters. FinTS 4.0 uses XML instead.

Some banks include FinTS 4 return codes or segments from the HBCI 2.2 PIN/TAN extension in FinTS 3.0 replies. HBCI was the predecessor to FinTS. Banks also sometimes mislabel two-step authentication as one-step.

In short, Finster tries to read bank replies in [quirks mode](https://en.wikipedia.org/wiki/Quirks_mode). When it accepts a known deviation from the spec, it logs a `warn!` message. If Finster doesn't work with your bank, please [open an issue](https://github.com/mbr/finster-rs/issues/new) describing what went wrong. Leave out credentials and account details.

## License

Finster's code is [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option. The [third-party specifications](https://github.com/mbr/finster-rs/blob/master/spec/README.md) have separate terms and are not included in the crate.
