use crate::Ledger;
use crate::domain::AccountType::{Hold, Main};
use crate::domain::{AccountAddress, ClientId, Money};
use crate::error::EngineError;
use serde::Serialize;

#[derive(Serialize)]
pub struct AccountBalance {
    #[serde(rename = "client")]
    pub client_id: ClientId,
    #[serde(rename = "available")]
    pub available_balance: Money,
    #[serde(rename = "held")]
    pub hold_balance: Money,
    #[serde(rename = "total")]
    pub total_balance: Money,
    #[serde(rename = "locked")]
    pub is_locked: bool,
}

impl Ledger {
    /// Returns one row per client, combining their main and hold accounts, ordered by client id.
    pub fn get_account_balances(&self) -> Result<Vec<AccountBalance>, EngineError> {
        let state = self
            .state
            .lock()
            .map_err(|_| EngineError::LockPoisoned("Ledger State".to_string()))?;

        let mut result: Vec<AccountBalance> = state
            .balances
            .iter()
            .filter(|(address, _)| address.1 == Main)
            .map(|(&AccountAddress(client_id, _), main)| {
                // The hold account only exists once a client has had a dispute
                let hold_balance = state
                    .balances
                    .get(&AccountAddress(client_id, Hold))
                    .map(|hold| hold.balance.clone())
                    .unwrap_or_else(|| Money::new(0, main.balance.currency()));

                let mut total_balance = main.balance.clone();
                total_balance += hold_balance.clone();

                AccountBalance {
                    client_id,
                    available_balance: main.balance.clone(),
                    hold_balance,
                    total_balance,
                    is_locked: main.is_locked,
                }
            })
            .collect();

        // HashMap order is random, so sort to keep the output stable
        result.sort_by_key(|account| account.client_id);

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{Currency, Deposit, Dispute, TransactionEvent, TransactionId};

    fn gbp(amount: i64) -> Money {
        Money::new(amount, Currency::Gbp)
    }

    fn deposit(ledger: &Ledger, client: u16, transaction_id: u32, amount: i64) {
        ledger
            .post(TransactionEvent::Deposit(Deposit {
                client: ClientId(client),
                transaction_id: TransactionId(transaction_id),
                amount: gbp(amount),
            }))
            .unwrap();
    }

    #[test]
    fn empty_ledger_has_no_balances() {
        assert!(Ledger::new().get_account_balances().unwrap().is_empty());
    }

    #[test]
    fn deposits_are_available_and_sorted_by_client() {
        let ledger = Ledger::new();
        deposit(&ledger, 3, 1, 300);
        deposit(&ledger, 1, 2, 100);
        deposit(&ledger, 2, 3, 200);

        let balances = ledger.get_account_balances().unwrap();

        let clients: Vec<u16> = balances.iter().map(|b| b.client_id.0).collect();
        assert_eq!(clients, vec![1, 2, 3]);
        for b in &balances {
            assert_eq!(b.available_balance, gbp(i64::from(b.client_id.0) * 100));
            assert_eq!(b.hold_balance, gbp(0));
            assert_eq!(b.total_balance, b.available_balance);
            assert!(!b.is_locked);
        }
    }

    #[test]
    fn disputed_amount_is_held_and_total_is_unchanged() {
        let ledger = Ledger::new();
        deposit(&ledger, 1, 1, 100);
        deposit(&ledger, 1, 2, 50);
        ledger
            .post(TransactionEvent::Dispute(Dispute {
                client: ClientId(1),
                transaction_id: TransactionId(2),
            }))
            .unwrap();

        let balances = ledger.get_account_balances().unwrap();

        assert_eq!(balances.len(), 1);
        assert_eq!(balances[0].available_balance, gbp(100));
        assert_eq!(balances[0].hold_balance, gbp(50));
        assert_eq!(balances[0].total_balance, gbp(150));
    }

    #[test]
    fn is_locked_comes_from_the_main_account() {
        let ledger = Ledger::new();
        deposit(&ledger, 1, 1, 100);
        deposit(&ledger, 2, 2, 100);
        {
            let mut state = ledger.state.lock().unwrap();
            state
                .get_or_create_account(AccountAddress(ClientId(1), Main))
                .is_locked = true;
            state
                .get_or_create_account(AccountAddress(ClientId(2), Hold))
                .is_locked = true;
        }

        let balances = ledger.get_account_balances().unwrap();

        assert!(balances[0].is_locked);
        assert!(!balances[1].is_locked);
    }
}
