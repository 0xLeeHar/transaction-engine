use crate::domain::ClientId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum AccountType {
    Main,
    Hold,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AccountAddress(pub ClientId, pub AccountType);

impl AccountAddress {
    /// This is the default WORLD address for accounts not modeled in our ledger
    pub const WORLD: AccountAddress = AccountAddress(ClientId(0), AccountType::Main);
}
