use crate::dtos::AccountExport;
use clap::Parser;
use std::io;
use std::path::PathBuf;
use trx_engine::domain::{ClientId, Currency, Money};

pub mod dtos;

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
    let r1 = AccountExport {
        client: ClientId(5),
        available: Money(2, Currency::Gbp),
        held: Money(2, Currency::Gbp),
        total: Money(2, Currency::Gbp),
        locked: false,
    };

    let r2 = AccountExport {
        client: ClientId(928),
        available: Money(33, Currency::Gbp),
        held: Money(84, Currency::Gbp),
        total: Money(39, Currency::Gbp),
        locked: true,
    };

    let accounts = vec![r1, r2];

    let mut writer = csv::Writer::from_writer(io::stdout().lock());
    for acc in &accounts {
        writer.serialize(acc)?;
    }
    writer.flush()?;
    Ok(())
}
