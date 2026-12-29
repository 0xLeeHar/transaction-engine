use crate::domain::{ClientId, Money, TransactionId};

pub enum TransactionEvent {
    Deposit {
        client: ClientId,
        transaction_id: TransactionId,
        amount: Money,
    },
    Withdrawal {
        client: ClientId,
        transaction_id: TransactionId,
        amount: Money,
    },
    Dispute {
        client: ClientId,
        transaction_id: TransactionId,
    },
    Resolve {
        client: ClientId,
        transaction_id: TransactionId,
    },
    Chargeback {
        client: ClientId,
        transaction_id: TransactionId,
    },
}
