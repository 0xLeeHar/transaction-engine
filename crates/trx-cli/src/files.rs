use crate::dtos::AccountExport;
use std::io;

pub fn print_accounts(accounts: Vec<AccountExport>) -> anyhow::Result<()> {
    let mut writer = csv::Writer::from_writer(io::stdout().lock());
    for acc in &accounts {
        writer.serialize(acc)?;
    }
    writer.flush()?;
    Ok(())
}
