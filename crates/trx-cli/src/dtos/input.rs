use anyhow::anyhow;
use serde::Deserialize;
use std::fmt;
use std::fmt::{Display, Formatter};
use std::str::FromStr;
use trx_engine::domain::{ClientId, Money, TransactionId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub enum TransactionType {
    Deposit,
    Withdrawal,
    Dispute,
    Resolve,
    Chargeback,
}

impl TransactionType {
    const ALL: [TransactionType; 5] = [
        TransactionType::Deposit,
        TransactionType::Withdrawal,
        TransactionType::Dispute,
        TransactionType::Resolve,
        TransactionType::Chargeback,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            TransactionType::Deposit => "deposit",
            TransactionType::Withdrawal => "withdrawal",
            TransactionType::Dispute => "dispute",
            TransactionType::Resolve => "resolve",
            TransactionType::Chargeback => "chargeback",
        }
    }
}

impl FromStr for TransactionType {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let search = s.trim();
        TransactionType::ALL
            .into_iter()
            .find(|t| t.as_str().eq_ignore_ascii_case(search))
            .ok_or_else(|| anyhow!("unknown transaction type {s:?}"))
    }
}

impl TryFrom<String> for TransactionType {
    type Error = anyhow::Error;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        s.parse()
    }
}

impl Display for TransactionType {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

// NOTE: We're using types from the engine here, which crosses a domain boundary, should be fine
pub struct AccountTransaction {
    pub event: TransactionType,
    pub client: ClientId,
    pub transaction_id: TransactionId,
    pub amount: Option<Money>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_all_types() {
        assert_eq!(
            "deposit".parse::<TransactionType>().unwrap(),
            TransactionType::Deposit
        );
        assert_eq!(
            "withdrawal".parse::<TransactionType>().unwrap(),
            TransactionType::Withdrawal
        );
        assert_eq!(
            "dispute".parse::<TransactionType>().unwrap(),
            TransactionType::Dispute
        );
        assert_eq!(
            "resolve".parse::<TransactionType>().unwrap(),
            TransactionType::Resolve
        );
        assert_eq!(
            "chargeback".parse::<TransactionType>().unwrap(),
            TransactionType::Chargeback
        );
    }

    #[test]
    fn trims_and_ignores_case() {
        assert_eq!(
            " Deposit ".parse::<TransactionType>().unwrap(),
            TransactionType::Deposit
        );
    }

    #[test]
    fn unknown_type_is_an_error() {
        let err = "refund".parse::<TransactionType>().unwrap_err();
        assert_eq!(err.to_string(), r#"unknown transaction type "refund""#);
    }

    #[test]
    fn display_round_trips() {
        for t in TransactionType::ALL {
            assert_eq!(t.to_string().parse::<TransactionType>().unwrap(), t);
        }
    }

    #[test]
    fn deserializes_from_csv_text() {
        let data = "type\n deposit\nChargeback\n";
        let mut reader = csv::ReaderBuilder::new()
            .trim(csv::Trim::All)
            .from_reader(data.as_bytes());
        let types: Vec<TransactionType> = reader
            .deserialize::<(TransactionType,)>()
            .map(|r| r.unwrap().0)
            .collect();
        assert_eq!(
            types,
            vec![TransactionType::Deposit, TransactionType::Chargeback]
        );
    }
}
