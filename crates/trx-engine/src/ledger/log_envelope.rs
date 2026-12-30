use crate::ledger::hash::{LogHash, first_hash, next_hash};
use crate::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub(super) struct LogEnvelope {
    entry: LogEntry,
    chain_hash: LogHash,
}

impl LogEnvelope {
    pub fn new(entry: LogEntry, last_hash: Option<LogHash>) -> Self {
        let entry_by = &entry.to_bytes();

        let new_hash = match last_hash {
            Some(last_hash) => next_hash(&last_hash, entry_by),
            None => first_hash(entry_by),
        };

        LogEnvelope {
            entry,
            chain_hash: new_hash,
        }
    }

    pub fn hash(&self) -> LogHash {
        self.chain_hash
    }
}

// WARNING! This is bin encoded. Do not modify the order; only add new variants at the end.
#[derive(Serialize, Deserialize)]
pub(super) enum LogEntry {
    LedgerCreated {
        timestamp: Timestamp,
    },
    AccountCreated {
        client_id: u16,
        account: String,
    },
    Deposit {
        client_id: u16,
        transaction_id: u32,
        amount: i64,
        currency: String,
    },
    Withdrawal {
        client_id: u16,
        transaction_id: u32,
        amount: i64,
        currency: String,
    },
    Dispute {
        client_id: u16,
        transaction_id: u32,
    },
    Resolve {
        client_id: u16,
        transaction_id: u32,
    },
    Chargeback {
        client_id: u16,
        transaction_id: u32,
    },
    AccountLocked {
        client_id: u16,
    },
    /// Written to the ledger log; its hash seeds the client's own log
    ClientCreated {
        client_id: u16,
    },
}

impl LogEntry {
    pub fn to_bytes(&self) -> Vec<u8> {
        postcard::to_allocvec(self).expect("log entries always encode")
    }

    #[allow(dead_code)]
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, postcard::Error> {
        postcard::from_bytes(bytes)
    }
}
