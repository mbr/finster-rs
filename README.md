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

Use `examples/credentials.json.example` as the template for `examples/credentials.json`, which Git ignores. The file has four string fields: `endpoint` (the bank's FinTS HTTPS URL), `bank_code` (BLZ), `user_id`, and `pin`. This example requires a bank that allows login and balance enquiries with a PIN alone. In your own application, use `login_with` to supply your registered FinTS product ID and version.

The client uses HTTPS by default. See [client coverage](docs/client-coverage.md) for supported operations and their limits. The wire parser, serializer, and segment types can also be used without the client.

The crate owes a lot to [python-fints](https://python-fints.readthedocs.io/), which served as the primary reference for understanding the protocol. The FinTS 3.0 specification documents are included in [`spec/`](spec/); see [`spec/README.md`](spec/README.md) for details and license terms.
