# finster

Finster is a [FinTS 3.0](https://www.fints.org/) client and message codec for Rust. Its CLI lists account balances and exports booked transactions as the bank's original `camt.052` XML.

## Quick start

Install with `cargo install finster --locked`. Create a private `personal.toml` (`chmod 600 personal.toml`) using your bank's FinTS endpoint and login:

```toml
endpoint = "https://bank.example/fints"
bank_code = "12345678"
user_id = "your-login"
pin = "your-pin"
# tan_medium = "exact registered device name"
```

Run `finster personal.toml sync` once. Paste the `system_id = "..."` it prints into `personal.toml`; don't redirect output over the file. Then run:

```sh
finster personal.toml accounts
finster personal.toml transactions export ./exports
```

The CLI never prompts. If your bank requests app approval, verify the request in your banking app. Banks that require a typed TAN or manual status check need an interactive client.

## Rust library

See the [API docs](https://docs.rs/finster), [balance example](https://github.com/mbr/finster-rs/blob/master/examples/hello.rs), and [operation coverage](https://github.com/mbr/finster-rs/blob/master/docs/client-coverage.md). Available operations depend on your bank and account. [python-fints](https://python-fints.readthedocs.io/) was a valuable protocol reference.

## Will it work with my bank?

It depends. FinTS 3.0 is a large specification, and parts of it contradict each other. Implementing and refining most of this library used about half a month's worth of tokens on a maxed-out AI subscription.

FinTS 3.0 uses its own wire format: each message is a sequence of numbered segments with fields separated by delimiters. FinTS 4.0 uses XML instead. The distinction can blur at the field level: we've seen a bank send `1040` (updated bank parameters), a return code the catalogue lists for FinTS 4, inside an otherwise ordinary FinTS 3.0 reply. That's a FinTS 4 code, not an XML message, and it doesn't switch the dialog to FinTS 4.

Banks don't always follow the spec either. For example, a bank can negotiate two-step authentication and then label its reply as one-step. Finster tolerates that particular mismatch and emits a `tracing::warn!` without changing the authentication method.

## License

Finster's code is [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option. The [third-party specifications](https://github.com/mbr/finster-rs/blob/master/spec/README.md) have separate terms and are not included in the crate.
