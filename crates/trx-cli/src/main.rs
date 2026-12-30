use clap::Parser;
use std::path::PathBuf;
use trx_engine::Ledger;
use trx_engine::domain::TransactionEvent;

use crate::dtos::AccountTransaction;
use crate::files::{print_accounts, read_csv};

mod dtos;
mod files;

#[derive(Parser)]
struct Args {
    /// Path to the transactions CSV
    input: PathBuf,
}

fn main() {
    let res = run(Args::parse());
    if let Err(e) = res {
        eprintln!("{e:#}");
    }
}

fn run(args: Args) -> anyhow::Result<()> {
    let ledger = Ledger::new();

    for row in read_csv(args.input)? {
        // A bad row or rejected transaction shouldn't stop the rest of the file
        if let Err(e) = row.and_then(|trx| post_transaction(&ledger, trx)) {
            eprintln!("{e:#}");
        }
    }

    let balances = ledger.get_account_balances()?;

    print_accounts(balances)
}

fn post_transaction(ledger: &Ledger, trx: AccountTransaction) -> anyhow::Result<()> {
    let event: TransactionEvent = trx.try_into()?;
    ledger.post(event)?;
    Ok(())
}
