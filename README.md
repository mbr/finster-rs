# finster

Finster is a [FinTS 3.0](https://www.fints.org/) crate for Rust. It is a FinTS sans-io library, a full client crate (although you can also use it to write a server) and ships with a CLI tool as well.

## CLI quick start

Install with `cargo install finster`. Create one private TOML file per bank login. Accounts that share a login use the same file. For example, `personal.toml`:

```toml
endpoint = "https://bank.example/fints"
bank_code = "12345678"
user_id = "your-login"
pin = "your-pin"

# Finster automatically selects a TAN device when the choice is unambiguous.
# Otherwise, set this to the device's exact name as registered with your bank.
# tan_medium = "My phone"

# FinTS requires a bank-issued system ID for PIN/TAN logins.
# Save this file, run `finster personal.toml sync` once, then replace
# the commented-out line below with the line it prints.
# system_id = "..."
```

Once your config is in place, you can retrieve data or send money:

```sh
# List accounts and their booked balances.
finster personal.toml accounts

# Export booked transactions as original camt.052 XML or add --format hledger.
finster personal.toml transactions export ./exports

# Preview a SEPA transfer locally. Add --send to submit it.
finster personal.toml transfer --to "$IBAN" --name "Alex Example" --amount 12.34
```

If you have multiple accounts, select one with `--from <IBAN>`. See `finster personal.toml transfer --help` for SEPA Instant and other options.

With `--send`, Finster automatically acknowledges exact payee matches after displaying the bank's notices. It never accepts a close match or a mismatch. Review any approval requests in your banking app. If you need to enter a TAN or check the approval status manually, use an interactive client.

## Client API

`LoginStep::Ready` gives you an `Arc<Capabilities>` with your accounts and permissions. After login, you can clone the same `Arc` from the client:

```rust
use finster::client::{Client, Error};
use finster::transport::Transport;

async fn balances(client: &mut Client<impl Transport>) -> Result<(), Error> {
    let caps = client.capabilities().clone();
    for (id, _) in caps.accounts() {
        let balance = client.balance(id).await?;
        println!("{}: {}", balance.product, balance.booked);
    }
    Ok(())
}
```

To handle TAN challenges, use `client.balance(id).start().await?` instead. Finster uses the typestate pattern to give you a single-use continuation for each step.

Finster uses [Buchfink](https://docs.rs/buchfink/0.3/) for ISO 20022 files.

## Will it work with my bank?

It depends. FinTS 3.0 is a large specification, and parts of it contradict each other. Implementing and refining most of this library used about half a month's worth of tokens on a maxed-out AI subscription.

FinTS 3.0 uses its own wire format: each message is a sequence of numbered segments with fields separated by delimiters. FinTS 4.0 uses XML instead.

Some banks include FinTS 4 return codes or segments from the HBCI 2.2 PIN/TAN extension in FinTS 3.0 replies. HBCI was the predecessor to FinTS. Banks also sometimes mislabel two-step authentication as one-step.

In short, Finster tries to read bank replies in [quirks mode](https://en.wikipedia.org/wiki/Quirks_mode). When it accepts a known deviation from the spec, it logs a `warn!` message. If Finster doesn't work with your bank, please [open an issue](https://github.com/mbr/finster-rs/issues/new) describing what went wrong. Leave out credentials and account details.

## License

Finster is dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE). The [third-party specifications](https://github.com/mbr/finster-rs/blob/master/spec/README.md) have separate terms and are not included in the crate.
