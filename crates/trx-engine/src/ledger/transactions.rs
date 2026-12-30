use crate::domain::AccountType::{Hold, Main};
use crate::domain::{
    AccountAddress, Chargeback, Deposit, Dispute, Resolve, TransactionEvent, Withdrawal,
};
use crate::error::EngineError;
use crate::ledger::log_envelope::LogEntry;
use crate::ledger::posting::Posting;
use crate::ledger::{DisputeStatus, Ledger};

impl Ledger {
    pub fn post(&self, event: TransactionEvent) -> Result<(), EngineError> {
        match event {
            TransactionEvent::Deposit(deposit) => self.post_deposit(deposit),
            TransactionEvent::Withdrawal(withdrawal) => self.post_withdrawal(withdrawal),
            TransactionEvent::Dispute(dispute) => self.post_dispute(dispute),
            TransactionEvent::Resolve(resolve) => self.post_resolve(resolve),
            TransactionEvent::Chargeback(chargeback) => self.post_chargeback(chargeback),
        }
    }

    fn post_deposit(&self, deposit: Deposit) -> Result<(), EngineError> {
        if deposit.amount.is_negative() {
            return Err(EngineError::NegativeAmount(deposit.transaction_id));
        }

        let from_addr = AccountAddress::WORLD;
        let to_addr = AccountAddress(deposit.client, Main);

        // A deposit from an unknown client opens their account
        let account = self.get_or_create_account(to_addr)?;
        let mut state = account
            .lock()
            .map_err(|_| EngineError::LockPoisoned("Account State".to_string()))?;

        let to_acc = state.balances.entry(Main).or_default();
        if to_acc.is_locked {
            return Err(EngineError::AccountLocked(deposit.client));
        }
        to_acc.balance += deposit.amount.clone();

        state.log.append_log(LogEntry::Deposit {
            client_id: deposit.client.0,
            transaction_id: deposit.transaction_id.0,
            amount: deposit.amount.amount_minor_units(),
            currency: deposit.amount.currency_code(),
        });

        let posting = Posting::new(
            deposit.transaction_id,
            from_addr,
            to_addr,
            deposit.amount.clone(),
            false,
        );

        state.postings.push(posting);

        Ok(())
    }

    fn post_withdrawal(&self, withdrawal: Withdrawal) -> Result<(), EngineError> {
        if withdrawal.amount.is_negative() {
            return Err(EngineError::NegativeAmount(withdrawal.transaction_id));
        }

        let from_addr = AccountAddress(withdrawal.client, Main);

        let account = self.get_or_create_account(from_addr)?;
        let mut state = account
            .lock()
            .map_err(|_| EngineError::LockPoisoned("Account State".to_string()))?;

        let from_acc = state.balances.entry(Main).or_default();

        if from_acc.balance < withdrawal.amount {
            return Err(EngineError::InsufficientFunds(withdrawal.client));
        }

        if from_acc.is_locked {
            return Err(EngineError::AccountLocked(withdrawal.client));
        }

        from_acc.balance -= withdrawal.amount.clone();

        state.log.append_log(LogEntry::Withdrawal {
            client_id: withdrawal.client.0,
            transaction_id: withdrawal.transaction_id.0,
            amount: withdrawal.amount.amount_minor_units(),
            currency: withdrawal.amount.currency_code(),
        });

        let posting = Posting::new(
            withdrawal.transaction_id,
            from_addr,
            AccountAddress::WORLD,
            withdrawal.amount.clone(),
            false,
        );

        state.postings.push(posting);

        Ok(())
    }

    fn post_dispute(&self, dispute: Dispute) -> Result<(), EngineError> {
        let from_addr = AccountAddress(dispute.client, Main);
        let to_addr = AccountAddress(dispute.client, Hold);

        let account = self.get_or_create_account(to_addr)?;
        let mut state = account
            .lock()
            .map_err(|_| EngineError::LockPoisoned("Account State".to_string()))?;

        if state.disputes.contains_key(&dispute.transaction_id) {
            return Err(EngineError::AlreadyDisputed(dispute.transaction_id));
        }

        let og_amount =
            state.get_transaction_account_amount(dispute.transaction_id, from_addr, false)?;

        let from_acc = state.balances.entry(Main).or_default();

        if from_acc.balance < og_amount {
            eprintln!(
                "Client {0} has a dispute for {1}{2} but only has {3} balance available",
                dispute.client.0,
                og_amount.amount_minor_units(),
                og_amount.currency_code(),
                from_acc.balance.amount_minor_units()
            )
        }

        from_acc.balance -= og_amount.clone();

        let to_acc = state.balances.entry(Hold).or_default();
        to_acc.balance += og_amount.clone();

        state
            .disputes
            .insert(dispute.transaction_id, DisputeStatus::Open);

        state.log.append_log(LogEntry::Dispute {
            client_id: dispute.client.0,
            transaction_id: dispute.transaction_id.0,
        });

        let posting = Posting::new(
            dispute.transaction_id,
            from_addr,
            to_addr,
            og_amount.clone(),
            true,
        );

        state.postings.push(posting);

        Ok(())
    }

    fn post_resolve(&self, resolve: Resolve) -> Result<(), EngineError> {
        let from_addr = AccountAddress(resolve.client, Hold);
        let to_addr = AccountAddress(resolve.client, Main);

        let account = self.get_or_create_account(from_addr)?;
        let mut state = account
            .lock()
            .map_err(|_| EngineError::LockPoisoned("Account State".to_string()))?;

        state.ensure_under_dispute(resolve.transaction_id)?;

        let og_amount =
            state.get_transaction_account_amount(resolve.transaction_id, from_addr, true)?;

        let from_acc = state.balances.entry(Hold).or_default();

        from_acc.balance -= og_amount.clone();

        let to_acc = state.balances.entry(Main).or_default();
        to_acc.balance += og_amount.clone();

        state.disputes.remove(&resolve.transaction_id);

        state.log.append_log(LogEntry::Resolve {
            client_id: resolve.client.0,
            transaction_id: resolve.transaction_id.0,
        });

        let posting = Posting::new(
            resolve.transaction_id,
            from_addr,
            to_addr,
            og_amount.clone(),
            false,
        );

        state.postings.push(posting);

        Ok(())
    }

    fn post_chargeback(&self, chargeback: Chargeback) -> Result<(), EngineError> {
        let from_addr = AccountAddress(chargeback.client, Hold);
        let to_addr = AccountAddress::WORLD;

        let account = self.get_or_create_account(from_addr)?;
        let mut state = account
            .lock()
            .map_err(|_| EngineError::LockPoisoned("Account State".to_string()))?;

        state.ensure_under_dispute(chargeback.transaction_id)?;

        let og_amount =
            state.get_transaction_account_amount(chargeback.transaction_id, from_addr, true)?;

        let from_acc = state.balances.entry(Hold).or_default();

        from_acc.balance -= og_amount.clone();

        state.balances.entry(Main).or_default().is_locked = true;

        state
            .disputes
            .insert(chargeback.transaction_id, DisputeStatus::ChargedBack);

        state.log.append_log(LogEntry::Chargeback {
            client_id: chargeback.client.0,
            transaction_id: chargeback.transaction_id.0,
        });
        state.log.append_log(LogEntry::AccountLocked {
            client_id: chargeback.client.0,
        });

        let posting = Posting::new(
            chargeback.transaction_id,
            from_addr,
            to_addr,
            og_amount.clone(),
            false,
        );

        state.postings.push(posting);

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{ClientId, Currency, Money, TransactionId};

    const CLIENT: ClientId = ClientId(1);
    const TX: TransactionId = TransactionId(1);

    fn deposit(ledger: &Ledger, tx: u32, amount: i64) -> Result<(), EngineError> {
        ledger.post(TransactionEvent::Deposit(Deposit {
            client: CLIENT,
            transaction_id: TransactionId(tx),
            amount: Money::new(amount, Currency::Gbp),
        }))
    }

    fn withdraw(ledger: &Ledger, tx: u32, amount: i64) -> Result<(), EngineError> {
        ledger.post(TransactionEvent::Withdrawal(Withdrawal {
            client: CLIENT,
            transaction_id: TransactionId(tx),
            amount: Money::new(amount, Currency::Gbp),
        }))
    }

    fn dispute(ledger: &Ledger) -> Result<(), EngineError> {
        ledger.post(TransactionEvent::Dispute(Dispute {
            client: CLIENT,
            transaction_id: TX,
        }))
    }

    fn resolve(ledger: &Ledger) -> Result<(), EngineError> {
        ledger.post(TransactionEvent::Resolve(Resolve {
            client: CLIENT,
            transaction_id: TX,
        }))
    }

    fn chargeback(ledger: &Ledger) -> Result<(), EngineError> {
        ledger.post(TransactionEvent::Chargeback(Chargeback {
            client: CLIENT,
            transaction_id: TX,
        }))
    }

    /// Asserts the client's (available, held, locked) state
    fn assert_account(ledger: &Ledger, available: i64, held: i64, locked: bool) {
        let balances = ledger.get_account_balances().unwrap();
        let account = &balances[0];
        assert_eq!(account.available_balance.amount_minor_units(), available);
        assert_eq!(account.hold_balance.amount_minor_units(), held);
        assert_eq!(account.is_locked, locked);
    }

    #[test]
    fn negative_amounts_are_rejected() {
        let ledger = Ledger::new();
        deposit(&ledger, 1, 100).unwrap();

        assert!(matches!(
            deposit(&ledger, 2, -5),
            Err(EngineError::NegativeAmount(_))
        ));
        assert!(matches!(
            withdraw(&ledger, 3, -5),
            Err(EngineError::NegativeAmount(_))
        ));
        assert_account(&ledger, 100, 0, false);
    }

    #[test]
    fn open_dispute_cannot_be_disputed_again() {
        let ledger = Ledger::new();
        deposit(&ledger, 1, 100).unwrap();
        dispute(&ledger).unwrap();

        assert!(matches!(
            dispute(&ledger),
            Err(EngineError::AlreadyDisputed(_))
        ));
        assert_account(&ledger, 0, 100, false);
    }

    #[test]
    fn resolved_dispute_cannot_be_resolved_or_charged_back() {
        let ledger = Ledger::new();
        deposit(&ledger, 1, 100).unwrap();
        dispute(&ledger).unwrap();
        resolve(&ledger).unwrap();

        assert!(matches!(resolve(&ledger), Err(EngineError::NotDisputed(_))));
        assert!(matches!(
            chargeback(&ledger),
            Err(EngineError::NotDisputed(_))
        ));
        assert_account(&ledger, 100, 0, false);
    }

    #[test]
    fn resolved_transaction_can_be_disputed_again() {
        let ledger = Ledger::new();
        deposit(&ledger, 1, 100).unwrap();
        dispute(&ledger).unwrap();
        resolve(&ledger).unwrap();
        dispute(&ledger).unwrap();

        assert_account(&ledger, 0, 100, false);
    }

    #[test]
    fn chargeback_removes_held_funds_and_locks_the_account() {
        let ledger = Ledger::new();
        deposit(&ledger, 1, 100).unwrap();
        deposit(&ledger, 2, 50).unwrap();
        dispute(&ledger).unwrap();
        chargeback(&ledger).unwrap();

        assert!(matches!(
            deposit(&ledger, 3, 10),
            Err(EngineError::AccountLocked(_))
        ));
        assert!(matches!(
            withdraw(&ledger, 4, 10),
            Err(EngineError::AccountLocked(_))
        ));
        assert_account(&ledger, 50, 0, true);
    }

    #[test]
    fn chargeback_is_final() {
        let ledger = Ledger::new();
        deposit(&ledger, 1, 100).unwrap();
        dispute(&ledger).unwrap();
        chargeback(&ledger).unwrap();

        assert!(matches!(
            chargeback(&ledger),
            Err(EngineError::NotDisputed(_))
        ));
        assert!(matches!(
            dispute(&ledger),
            Err(EngineError::AlreadyDisputed(_))
        ));
        assert_account(&ledger, 0, 0, true);
    }
}
