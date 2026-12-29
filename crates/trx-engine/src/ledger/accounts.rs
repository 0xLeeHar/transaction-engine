use crate::domain::AccountAddress;
use crate::ledger::log::LogEntry;
use crate::ledger::{AccountBalance, LedgerState};

impl LedgerState {
    /// Returns the balance for `address`, opening it at zero when new
    pub(super) fn get_or_create_account(&mut self, address: AccountAddress) -> &mut AccountBalance {
        if !self.balances.contains_key(&address) {
            let AccountAddress(client_id, account_type) = address;
            self.append_log(LogEntry::AccountCreated {
                client_id: client_id.into(),
                account: format!("{account_type:?}"),
            });
        }

        self.balances.entry(address).or_default()
    }
}
