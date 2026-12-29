use serde::Serialize;
use trx_engine::domain::{ClientId, Money};

#[derive(Debug, Serialize)]
pub struct AccountExport {
    pub client: ClientId,
    pub available: Money,
    pub held: Money,
    pub total: Money,
    pub locked: bool,
}
