use crate::domain::{AccountAddress, ClientId, Money, TransactionId};

pub(crate) struct Posting {
    pub client_id: ClientId,
    pub transaction_id: TransactionId,
    pub is_dispute: bool,
    moves: Vec<Move>,
}

pub(crate) struct Move {
    pub(crate) account: AccountAddress,
    #[allow(dead_code)]
    pub(crate) side: Side,
    pub(crate) amount: Money,
}

pub enum Side {
    Credit,
    Debit,
}

impl Posting {
    pub fn new(
        client_id: ClientId,
        transaction_id: TransactionId,
        from_acc: AccountAddress,
        to_acc: AccountAddress,
        amount: Money,
        is_dispute: bool,
    ) -> Self {
        Posting {
            client_id,
            transaction_id,
            is_dispute,
            moves: vec![
                Move {
                    account: from_acc,
                    side: Side::Debit,
                    amount: amount.clone(),
                },
                Move {
                    account: to_acc,
                    side: Side::Credit,
                    amount: amount.clone(),
                },
            ],
        }
    }

    pub fn get_move_for_account(&self, address: AccountAddress) -> Option<&Move> {
        self.moves.iter().find(|d| d.account == address)
    }
}
