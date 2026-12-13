# finster

Finster is a [FinTS 3.0](https://www.fints.org/) codec for Rust. It uses Serde to encode and decode FinTS segments without doing any I/O. You can use it to write a client or a server.

Finster ships with a small HTTPS client and a CLI for checking balances, exporting booked transactions as `camt.052` XML and sending SEPA transfers.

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

## SEPA transfers

Preview a single EUR transfer locally, without contacting the bank:

```sh
finster personal.toml transfer --to "$IBAN" --name "Alex Example" --amount 12.34 --purpose "Invoice 42"
```

Add `--send` to submit it. The bank may execute it without an app prompt. If the login has multiple accounts, specify `--from <IBAN>`. Payment details in command-line arguments can appear in shell history and process listings.

Add `--instant` for SEPA Instant. Finster never requests conversion to a regular transfer. If the bank requests a status inquiry (`3045`), Finster waits for the prescribed interval and checks once without resending the payment. The status may not be available yet.

Use `--show-bank-messages` with `--send` to see additional status notices (`3982`) and rejection explanations (`9210`) on stderr. These can contain private information.

Some banks require separate confirmation even when the recipient matches. If Finster reports that the bank **invalidated the initial approval**, review the disclosure and every report notice printed on stderr. These can contain private information. To authorize a new transfer with the same notices, add `--confirm-match <DISCLOSURE>` to the `--send` command (use `--confirm-match ''` if there was no disclosure). Repeat `--confirm-match <NOTICE>` once for each report notice in order, including duplicates. Pass the exact text, not the surrounding display quotes. Finster will not confirm changed notices, a mismatch or a missing result.

Each `--send` starts a new payment, not a verification preview. A bank may waive the payee check and execute immediately. Finster reports an unverified submission as a warning with a nonzero exit status, not a rejection. A rejected confirmation can also mean the payment already executed. In either case, or if the outcome is uncertain, do not resubmit. Check your bank records first.

## Client API

The client uses the typestate pattern to model interactions with the bank. For example, a TAN challenge gives you a continuation that accepts a TAN, but can't be reused or mistaken for a device selection.

Finster uses [Buchfink](https://docs.rs/buchfink/0.2/) for ISO 20022 files. Payment status reports expose the original XML alongside a `buchfink::pain002::Header` and the payment groups. Finster negotiates the format with the bank and keeps the original payment bytes through verification and authorization. The CLI exports booked CAMT documents without rewriting them.

## Will it work with my bank?

It depends. FinTS 3.0 is a large specification, and parts of it contradict each other. Implementing and refining most of this library used about half a month's worth of tokens on a maxed-out AI subscription.

FinTS 3.0 uses its own wire format: each message is a sequence of numbered segments with fields separated by delimiters. FinTS 4.0 uses XML instead.

Some banks include FinTS 4 return codes or segments from the HBCI 2.2 PIN/TAN extension in FinTS 3.0 replies. HBCI was the predecessor to FinTS. Banks also sometimes mislabel two-step authentication as one-step.

In short, Finster tries to read bank replies in [quirks mode](https://en.wikipedia.org/wiki/Quirks_mode). When it accepts a known deviation from the spec, it logs a `warn!` message. If Finster doesn't work with your bank, please [open an issue](https://github.com/mbr/finster-rs/issues/new) describing what went wrong. Leave out credentials and account details.

## License

Finster's code is [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option. The [third-party specifications](https://github.com/mbr/finster-rs/blob/master/spec/README.md) have separate terms and are not included in the crate.
