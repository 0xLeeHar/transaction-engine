use crate::domain::AccountType::{Hold, Main};
use crate::domain::{
    AccountAddress, Chargeback, Deposit, Dispute, Resolve, TransactionEvent, Withdrawal,
};
use crate::error::EngineError;
use crate::ledger::Ledger;
use crate::ledger::log::LogEntry;
use crate::ledger::posting::Posting;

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
        let from_addr = AccountAddress::WORLD;
        let to_addr = AccountAddress(deposit.client, Main);
        let mut state = self
            .state
            .lock()
            .map_err(|_| EngineError::LockPoisoned("Ledger State".to_string()))?;

        let to_acc = state.get_or_create_account(to_addr);
        if to_acc.is_locked {
            return Err(EngineError::AccountLocked(deposit.client));
        }
        to_acc.balance += deposit.amount.clone();

        state.append_log(LogEntry::Deposit {
            client_id: deposit.client.0,
            transaction_id: deposit.transaction_id.0,
            amount: deposit.amount.amount_minor_units(),
            currency: deposit.amount.currency_code(),
        });

        let posting = Posting::new(
            deposit.client,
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
        let from_addr = AccountAddress(withdrawal.client, Main);
        let mut state = self
            .state
            .lock()
            .map_err(|_| EngineError::LockPoisoned("Ledger State".to_string()))?;

        let from_acc = state.get_or_create_account(from_addr);

        if from_acc.balance < withdrawal.amount {
            return Err(EngineError::InsufficientFunds(withdrawal.client));
        }

        if from_acc.is_locked {
            return Err(EngineError::AccountLocked(withdrawal.client));
        }

        from_acc.balance -= withdrawal.amount.clone();

        state.append_log(LogEntry::Withdrawal {
            client_id: withdrawal.client.0,
            transaction_id: withdrawal.transaction_id.0,
            amount: withdrawal.amount.amount_minor_units(),
            currency: withdrawal.amount.currency_code(),
        });

        let posting = Posting::new(
            withdrawal.client,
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

        let mut state = self
            .state
            .lock()
            .map_err(|_| EngineError::LockPoisoned("Ledger State".to_string()))?;

        let og_amount = state
            .get_transaction(dispute.client, dispute.transaction_id, false)
            .ok_or(EngineError::TransactionNotFound(dispute.transaction_id))?
            .get_move_for_account(from_addr)
            .ok_or(EngineError::TransactionNotFound(dispute.transaction_id))?
            .amount
            .clone();

        let from_acc = state.get_or_create_account(from_addr);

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

        let to_acc = state.get_or_create_account(to_addr);
        to_acc.balance += og_amount.clone();

        state.append_log(LogEntry::Dispute {
            client_id: dispute.client.0,
            transaction_id: dispute.transaction_id.0,
        });

        let posting = Posting::new(
            dispute.client,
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

        let mut state = self
            .state
            .lock()
            .map_err(|_| EngineError::LockPoisoned("Ledger State".to_string()))?;

        let og_amount = state
            .get_transaction(resolve.client, resolve.transaction_id, true)
            .ok_or(EngineError::TransactionNotFound(resolve.transaction_id))?
            .get_move_for_account(from_addr)
            .ok_or(EngineError::TransactionNotFound(resolve.transaction_id))?
            .amount
            .clone();

        let from_acc = state.get_or_create_account(from_addr);

        from_acc.balance -= og_amount.clone();

        let to_acc = state.get_or_create_account(to_addr);
        to_acc.balance += og_amount.clone();

        state.append_log(LogEntry::Resolve {
            client_id: resolve.client.0,
            transaction_id: resolve.transaction_id.0,
        });

        let posting = Posting::new(
            resolve.client,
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

        let mut state = self
            .state
            .lock()
            .map_err(|_| EngineError::LockPoisoned("Ledger State".to_string()))?;

        let og_amount = state
            .get_transaction(chargeback.client, chargeback.transaction_id, true)
            .ok_or(EngineError::TransactionNotFound(chargeback.transaction_id))?
            .get_move_for_account(from_addr)
            .ok_or(EngineError::TransactionNotFound(chargeback.transaction_id))?
            .amount
            .clone();

        let from_acc = state.get_or_create_account(from_addr);

        from_acc.balance -= og_amount.clone();

        state.append_log(LogEntry::Resolve {
            client_id: chargeback.client.0,
            transaction_id: chargeback.transaction_id.0,
        });

        let posting = Posting::new(
            chargeback.client,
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
