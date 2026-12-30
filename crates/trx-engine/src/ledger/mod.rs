use crate::domain::{AccountAddress, AccountType, ClientId, Money, TransactionId};
use crate::error::EngineError;
use crate::ledger::audit_log::AuditLog;
use crate::ledger::log_envelope::LogEntry;
use crate::ledger::posting::Posting;
use crate::time::current_timestamp;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};

mod accounts;
mod audit_log;
mod hash;
mod log_envelope;
mod posting;
pub mod reports;
pub mod transactions;

pub struct Ledger {
    accounts: RwLock<HashMap<ClientId, Arc<Mutex<AccountState>>>>,
    /// Records new clients. Each entry's hash seeds that client's own log.
    ledger_log: Mutex<AuditLog>,
}

struct AccountState {
    /// Materialized view of the accounts and their current balances.
    balances: HashMap<AccountType, AccountBalance>,
    /// The history of the transactions
    postings: Vec<Posting>,
    /// Transactions that are under dispute or charged back. Resolving removes the entry.
    disputes: HashMap<TransactionId, DisputeStatus>,
    /// A chain hashed audit log of events
    log: AuditLog,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DisputeStatus {
    Open,
    /// Final: the transaction can't be disputed again
    ChargedBack,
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
        let mut log = AuditLog::default();

        log.append_log(LogEntry::LedgerCreated {
            timestamp: current_timestamp(),
        });

        Ledger {
            accounts: RwLock::new(HashMap::new()),
            ledger_log: Mutex::new(log),
        }
    }
}

impl AccountState {
    fn ensure_under_dispute(&self, transaction_id: TransactionId) -> Result<(), EngineError> {
        match self.disputes.get(&transaction_id) {
            Some(DisputeStatus::Open) => Ok(()),
            _ => Err(EngineError::NotDisputed(transaction_id)),
        }
    }

    pub fn get_transaction(
        &self,
        transaction_id: TransactionId,
        is_dispute: bool,
    ) -> Option<&Posting> {
        self.postings
            .iter()
            .find(|x| x.transaction_id == transaction_id && x.is_dispute == is_dispute)
    }

    pub fn get_transaction_account_amount(
        &self,
        transaction_id: TransactionId,
        address: AccountAddress,
        is_dispute: bool,
    ) -> Result<Money, EngineError> {
        let amount = self
            .get_transaction(transaction_id, is_dispute)
            .ok_or(EngineError::TransactionNotFound(transaction_id))?
            .get_move_for_account(address)
            .ok_or(EngineError::TransactionNotFound(transaction_id))?
            .amount
            .clone();

        Ok(amount)
    }
}
