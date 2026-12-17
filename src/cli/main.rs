//! Queries accounts, exports transaction reports and submits SEPA transfers.

mod accounts;
mod export;
mod session;
mod transfer;

use std::{error::Error, path::PathBuf, process::ExitCode};

use clap::{Parser, Subcommand};

/// Accesses a FinTS bank using an explicitly selected login.
#[derive(Parser)]
#[command(
    name = "finster",
    version,
    about = "Query FinTS accounts, export booked transactions and send SEPA transfers",
    after_long_help = "Bank feedback goes to stderr and may contain private information."
)]
struct Cli {
    /// Bank login configuration (TOML).
    config: PathBuf,
    /// Operation to perform.
    #[command(subcommand)]
    command: Command,
}

/// Top-level banking operations.
#[derive(Subcommand)]
enum Command {
    /// Register a new customer system and print its system_id as TOML.
    #[command(override_usage = "finster <CONFIG> sync")]
    Sync,
    /// List accounts and booked balances.
    #[command(override_usage = "finster <CONFIG> accounts")]
    Accounts,
    /// Preview or send a single immediate EUR SEPA transfer.
    ///
    /// Finster only contacts the bank if you pass --send.
    /// Payment details can appear in shell history and process listings.
    #[command(
        verbatim_doc_comment,
        override_usage = "finster <CONFIG> transfer --to <IBAN> --name <NAME> --amount <EUR> [OPTIONS]"
    )]
    Transfer(transfer::Transfer),
    /// Work with booked transaction history.
    #[command(subcommand, override_usage = "finster <CONFIG> transactions <COMMAND>")]
    Transactions(Transactions),
}

/// Transaction history operations.
#[derive(Subcommand)]
enum Transactions {
    /// Export all available booked transactions without overwriting files.
    #[command(override_usage = "finster <CONFIG> transactions export [OPTIONS] <DIRECTORY>")]
    Export {
        /// Output format.
        #[arg(long, value_enum, default_value = "camt")]
        format: export::Format,
        /// Destination directory for private files.
        directory: PathBuf,
    },
}

/// Runs one command per invocation and closes completed enquiry dialogs.
async fn run(cli: Cli) -> Result<(), Box<dyn Error>> {
    let mut client = match cli.command {
        Command::Sync => return session::synchronize(&cli.config).await,
        Command::Transfer(args) => return transfer::run(&cli.config, args).await,
        Command::Accounts => {
            let mut client = session::connect(&cli.config).await?;
            accounts::run(&mut client).await?;
            client
        }
        Command::Transactions(Transactions::Export { directory, format }) => {
            let mut client = session::connect(&cli.config).await?;
            export::run(&mut client, &directory, format).await?;
            client
        }
    };
    client.close().await?;
    Ok(())
}

/// Prints command errors without exposing debug representations.
#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    match run(Cli::parse()).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("finster: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::{Cli, Command, Transactions, export::Format};

    /// Requires positional paths and never substitutes implicit destinations.
    #[test]
    fn parses_only_explicit_invocations() {
        for args in [
            vec!["finster", "accounts"],
            vec!["finster", "bank.toml", "transactions", "export"],
        ] {
            assert!(Cli::try_parse_from(args).is_err());
        }
        assert!(matches!(
            Cli::try_parse_from(["finster", "bank.toml", "accounts"])
                .expect("accounts invocation")
                .command,
            Command::Accounts
        ));
        let cli = Cli::try_parse_from(["finster", "bank.toml", "transactions", "export", "out"])
            .expect("export invocation");
        assert_eq!(cli.config.to_str(), Some("bank.toml"));
        let Command::Transactions(Transactions::Export { directory, format }) = cli.command else {
            panic!("expected a transaction export");
        };
        assert_eq!(directory.to_str(), Some("out"));
        assert!(matches!(format, Format::Camt));
        let cli = Cli::try_parse_from([
            "finster",
            "bank.toml",
            "transactions",
            "export",
            "--format",
            "hledger",
            "out",
        ])
        .expect("journal invocation");
        assert!(matches!(
            cli.command,
            Command::Transactions(Transactions::Export {
                format: Format::Hledger,
                ..
            })
        ));
    }
}
