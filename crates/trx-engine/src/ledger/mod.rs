use crate::domain::{AccountAddress, ClientId, Money, TransactionId};
use crate::ledger::log::{LogEntry, LogEnvelope};
use crate::ledger::posting::Posting;
use crate::time::current_timestamp;
use std::collections::HashMap;
use std::sync::Mutex;

mod accounts;
mod hash;
mod log;
mod posting;
pub mod reports;
pub mod transactions;

pub struct Ledger {
    state: Mutex<LedgerState>,
}

struct LedgerState {
    /// Materialized view of the accounts and their current balances.
    balances: HashMap<AccountAddress, AccountBalance>,
    /// The history of the transactions
    postings: Vec<Posting>,
    /// A chain hashed audit log of events
    log: Vec<LogEnvelope>,
}

struct AccountBalance {
    pub balance: Money,
    pub is_locked: bool,
}

impl Default for AccountBalance {
    fn default() -> Self {
        AccountBalance {
            balance: Money::default(),
            is_locked: false,
        }
    }
}

impl Ledger {
    pub fn new() -> Self {
        let log: Vec<LogEnvelope> = vec![LogEnvelope::new(
            LogEntry::LedgerCreated {
                timestamp: current_timestamp(),
            },
            None,
        )];

        let state = LedgerState {
            balances: HashMap::new(),
            postings: Vec::new(),
            log,
        };

        Ledger {
            state: Mutex::new(state),
        }
    }
}

impl LedgerState {
    pub fn get_transaction(
        &self,
        client_id: ClientId,
        transaction_id: TransactionId,
        is_dispute: bool,
    ) -> Option<&Posting> {
        self.postings.iter().find(|x| {
            x.client_id == client_id
                && x.transaction_id == transaction_id
                && x.is_dispute == is_dispute
        })
    }
}
