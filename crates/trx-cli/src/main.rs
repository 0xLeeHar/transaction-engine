use clap::Parser;
use rayon::ThreadPoolBuilder;
use rayon::prelude::*;
use std::num::NonZeroUsize;
use std::path::PathBuf;
use trx_engine::Ledger;
use trx_engine::domain::TransactionEvent;

use crate::dtos::AccountTransaction;
use crate::files::{print_accounts, read_csv};

mod dtos;
mod files;

const ROWS_PER_THREAD: usize = 100;

#[derive(Parser)]
struct Args {
    /// Path to the transactions CSV
    input: PathBuf,

    /// Number of threads used to post transactions
    #[arg(short, long, default_value = "1")]
    threads: NonZeroUsize,
}

fn main() {
    let res = run(Args::parse());
    if let Err(e) = res {
        eprintln!("{e:#}");
    }
}

fn run(args: Args) -> anyhow::Result<()> {
    let ledger = Ledger::new();

    let threads = args.threads.get();
    let pool = ThreadPoolBuilder::new().num_threads(threads).build()?;
    let mut rows = read_csv(args.input)?;

    loop {
        let batch: Vec<_> = rows.by_ref().take(threads * ROWS_PER_THREAD).collect();
        if batch.is_empty() {
            break;
        }
        pool.install(|| post_batch(&ledger, batch, threads));
    }

    let balances = ledger.get_account_balances()?;

    print_accounts(balances)
}

/// Posts a batch in parallel, returning once every row is done.
///
/// Rows are shared out by client rather than in even slices: a client's transactions must be
/// posted in file order, so they all have to go to the same thread.
fn post_batch(ledger: &Ledger, batch: Vec<anyhow::Result<AccountTransaction>>, threads: usize) {
    let mut queues: Vec<Vec<AccountTransaction>> = Vec::new();
    queues.resize_with(threads, Vec::new);

    // A bad row or rejected transaction shouldn't stop the rest of the file
    for row in batch {
        match row {
            Ok(trx) => queues[usize::from(trx.client.0) % threads].push(trx),
            Err(e) => eprintln!("{e:#}"),
        }
    }

    queues.into_par_iter().for_each(|queue| {
        for trx in queue {
            if let Err(e) = post_transaction(ledger, trx) {
                eprintln!("{e:#}");
            }
        }
    });
}

fn post_transaction(ledger: &Ledger, trx: AccountTransaction) -> anyhow::Result<()> {
    let event: TransactionEvent = trx.try_into()?;
    ledger.post(event)?;
    Ok(())
}
