use crate::dtos::AccountTransaction;
use anyhow::Context;
use std::fs::File;
use std::io::{self, Read};
use std::path::PathBuf;
use trx_engine::AccountBalance;

pub fn read_csv(
    path: PathBuf,
) -> anyhow::Result<impl Iterator<Item = anyhow::Result<AccountTransaction>>> {
    let file = File::open(&path).with_context(|| format!("could not open {}", path.display()))?;

    read_transactions(file)
}

fn read_transactions<R: Read>(
    reader: R,
) -> anyhow::Result<impl Iterator<Item = anyhow::Result<AccountTransaction>>> {
    let mut reader = csv::ReaderBuilder::new()
        .trim(csv::Trim::All)
        .flexible(true) // ignored extra columns
        .from_reader(reader); // buffers internally

    let headers = reader.headers()?.clone();

    Ok(reader.into_records().map(move |record| {
        let record = record?;
        Ok(record.deserialize(Some(&headers))?)
    }))
}

pub fn print_accounts(accounts: Vec<AccountBalance>) -> anyhow::Result<()> {
    let mut writer = csv::Writer::from_writer(io::stdout().lock());
    for acc in &accounts {
        writer.serialize(acc)?;
    }
    writer.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(rows: &str) -> Vec<anyhow::Result<AccountTransaction>> {
        let data = format!("type, client, tx, amount\n{rows}");
        read_transactions(data.as_bytes()).unwrap().collect()
    }

    #[test]
    fn parses_rows_with_irregular_spacing() {
        let rows = read("deposit,4,6,0.125\n  withdrawal  ,  5  ,  9  ,  0.0001\n");

        let first = rows[0].as_ref().unwrap();
        assert_eq!(first.event.as_str(), "deposit");
        assert_eq!(first.client.0, 4);
        assert_eq!(first.transaction_id.0, 6);
        assert_eq!(first.amount.unwrap().to_string(), "0.125");

        let second = rows[1].as_ref().unwrap();
        assert_eq!(second.event.as_str(), "withdrawal");
        assert_eq!(second.client.0, 5);
        assert_eq!(second.transaction_id.0, 9);
        assert_eq!(second.amount.unwrap().to_string(), "0.0001");
    }

    #[test]
    fn amount_can_be_blank_or_left_out() {
        let rows = read("dispute, 1, 1,\ndispute, 1, 1\n");

        assert_eq!(rows.len(), 2);
        for row in rows {
            assert_eq!(row.unwrap().amount, None);
        }
    }

    #[test]
    fn large_amounts_keep_their_precision() {
        let rows = read("deposit, 1, 1, 922337203685477.5807\n");

        let amount = rows[0].as_ref().unwrap().amount.unwrap();
        assert_eq!(amount.to_string(), "922337203685477.5807");
    }

    #[test]
    fn extra_columns_are_ignored() {
        let rows = read("deposit, 1, 2, 1.5, extra, 99\n");

        let row = rows[0].as_ref().unwrap();
        assert_eq!(row.transaction_id.0, 2);
        assert_eq!(row.amount.unwrap().to_string(), "1.5");
    }

    #[test]
    fn reading_continues_after_a_malformed_row() {
        let rows = read("refund, 1, 1, 1.0\ndeposit, 1, 2, 1.0\n");

        assert_eq!(rows.len(), 2);
        assert!(rows[0].is_err());
        assert_eq!(rows[1].as_ref().unwrap().transaction_id.0, 2);
    }

    /// Never reaches EOF, so collecting the whole input would hang.
    struct EndlessRows(usize);

    impl Read for EndlessRows {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            const ROW: &[u8] = b"deposit,1,1,1.0\n";
            for byte in buf.iter_mut() {
                *byte = ROW[self.0 % ROW.len()];
                self.0 += 1;
            }
            Ok(buf.len())
        }
    }

    #[test]
    fn rows_are_read_lazily() {
        let input = "type,client,tx,amount\n".as_bytes().chain(EndlessRows(0));

        let rows: Vec<_> = read_transactions(input).unwrap().take(3).collect();

        assert_eq!(rows.len(), 3);
        assert!(rows.iter().all(|row| row.is_ok()));
    }

    #[test]
    fn missing_file_error_names_the_path() {
        let err = read_csv(PathBuf::from("does-not-exist.csv")).err().unwrap();

        assert_eq!(err.to_string(), "could not open does-not-exist.csv");
    }
}
