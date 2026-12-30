use crate::Ledger;
use crate::domain::{AccountAddress, ClientId};
use crate::error::EngineError;
use crate::ledger::AccountState;
use crate::ledger::audit_log::AuditLog;
use crate::ledger::log_envelope::LogEntry;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

impl Ledger {
    /// Returns the client's state, creating it when new and opening `address` at zero.
    pub(super) fn get_or_create_account(
        &self,
        address: AccountAddress,
    ) -> Result<Arc<Mutex<AccountState>>, EngineError> {
        let AccountAddress(client_id, account_type) = address;

        // Most clients already exist, so try the shared lock first
        let existing = self
            .accounts
            .read()
            .map_err(|_| EngineError::LockPoisoned("Accounts".to_string()))?
            .get(&client_id)
            .cloned();

        let account = match existing {
            Some(account) => account,
            None => self.create_client(client_id)?,
        };

        {
            let mut state = account
                .lock()
                .map_err(|_| EngineError::LockPoisoned("Account State".to_string()))?;

            if !state.balances.contains_key(&account_type) {
                state.log.append_log(LogEntry::AccountCreated {
                    client_id: client_id.into(),
                    account: format!("{account_type:?}"),
                });
                state.balances.entry(account_type).or_default();
            }
        }

        Ok(account)
    }

    /// Records the client in the ledger log and seeds the client's own log with that entry's hash.
    fn create_client(&self, client_id: ClientId) -> Result<Arc<Mutex<AccountState>>, EngineError> {
        let mut accounts = self
            .accounts
            .write()
            .map_err(|_| EngineError::LockPoisoned("Accounts".to_string()))?;

        // Another thread may have added the client before we got the write lock
        if let Some(account) = accounts.get(&client_id) {
            return Ok(account.clone());
        }

        let seed = self
            .ledger_log
            .lock()
            .map_err(|_| EngineError::LockPoisoned("Ledger Log".to_string()))?
            .append_log(LogEntry::ClientCreated {
                client_id: client_id.into(),
            });

        let account = Arc::new(Mutex::new(AccountState {
            balances: HashMap::new(),
            postings: Vec::new(),
            disputes: HashMap::new(),
            log: AuditLog::with_seed(seed),
        }));
        accounts.insert(client_id, account.clone());

        Ok(account)
    }
}
