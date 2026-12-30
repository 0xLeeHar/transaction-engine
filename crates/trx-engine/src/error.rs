use crate::domain::{ClientId, TransactionId};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("{0}")]
    Other(String),
    #[error("The money value had an unexpected precision of {1} for currency {0}")]
    PrecisionError(String, u32),
    #[error("Posting for transaction {0} does not balance: credits minus debits is {1}")]
    UnbalancedPosting(TransactionId, i128),
    #[error("Posting for transaction {0} mixes currencies across its moves")]
    CurrencyMismatch(TransactionId),
    #[error("Lock {0} was poisoned")]
    LockPoisoned(String),
    #[error("Client {0} has insufficient funds")]
    InsufficientFunds(ClientId),
    #[error("Could not find transaction {0}")]
    TransactionNotFound(TransactionId),
    #[error("Account {0} is locked")]
    AccountLocked(ClientId),
    #[error("Transaction {0} has a negative amount")]
    NegativeAmount(TransactionId),
    #[error("Transaction {0} is already disputed or charged back")]
    AlreadyDisputed(TransactionId),
    #[error("Transaction {0} is not under dispute")]
    NotDisputed(TransactionId),
}
