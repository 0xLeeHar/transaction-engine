use crate::domain::{ClientId, Money, TransactionId};

pub enum TransactionEvent {
    Deposit(Deposit),
    Withdrawal(Withdrawal),
    Dispute(Dispute),
    Resolve(Resolve),
    Chargeback(Chargeback),
}

pub struct Deposit {
    pub client: ClientId,
    pub transaction_id: TransactionId,
    pub amount: Money,
}

pub struct Withdrawal {
    pub client: ClientId,
    pub transaction_id: TransactionId,
    pub amount: Money,
}

pub struct Dispute {
    pub client: ClientId,
    pub transaction_id: TransactionId,
}

pub struct Resolve {
    pub client: ClientId,
    pub transaction_id: TransactionId,
}

pub struct Chargeback {
    pub client: ClientId,
    pub transaction_id: TransactionId,
}
