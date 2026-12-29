use clap::Parser;
use rust_decimal::Decimal;
use std::path::PathBuf;
use trx_engine::Ledger;
use trx_engine::domain::{ClientId, TransactionEvent, TransactionId};

use crate::dtos::{AccountExport, AccountTransaction, TransactionType};
use crate::files::print_accounts;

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
        eprintln!("{}", e);
    }
}

fn run(args: Args) -> anyhow::Result<()> {
    let ledger = Ledger::new();

    let trx = AccountTransaction {
        event: TransactionType::Deposit,
        client: ClientId(3),
        transaction_id: TransactionId(3),
        amount: Some(Decimal::new(3, 0)),
    };

    let s: TransactionEvent = trx
        .try_into()
        .expect("failed to convert to TransactionEvent");
    let _ = ledger.post(s);
    //
    // let r1 = AccountExport {
    //     client: ClientId(5),
    //     available: Money(2, Currency::Gbp),
    //     held: Money(2, Currency::Gbp),
    //     total: Money(2, Currency::Gbp),
    //     locked: false,
    // };
    //
    // let r2 = AccountExport {
    //     client: ClientId(928),
    //     available: Money(33, Currency::Gbp),
    //     held: Money(84, Currency::Gbp),
    //     total: Money(39, Currency::Gbp),
    //     locked: true,
    // };

    // let accounts = vec![r1, r2];
    // print_accounts(accounts)

    Ok(())
}
