use anyhow::{Context, anyhow};
use rust_decimal::Decimal;
use rust_decimal::prelude::Zero;
use serde::Deserialize;
use std::fmt;
use std::fmt::{Display, Formatter};
use std::str::FromStr;
use trx_engine::domain::{
    Chargeback, ClientId, Currency, Deposit, Dispute, Money, Resolve, TransactionEvent,
    TransactionId, Withdrawal,
};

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
#[derive(Debug, Deserialize)]
pub struct AccountTransaction {
    #[serde(rename = "type")]
    pub event: TransactionType,
    pub client: ClientId,
    #[serde(rename = "tx")]
    pub transaction_id: TransactionId,
    // Parsed from the text directly; the default goes through f64 and can lose precision
    #[serde(default, with = "rust_decimal::serde::str_option")]
    pub amount: Option<Decimal>,
}

impl TryFrom<AccountTransaction> for TransactionEvent {
    type Error = anyhow::Error;

    /// Deposits and withdrawals must have an amount; disputes, resolves and
    /// chargebacks refer to an earlier transaction, so any amount is ignored.
    fn try_from(value: AccountTransaction) -> Result<Self, Self::Error> {
        // There is no Currency in the input data, hard code this to the default for now.
        // NOTE: I wouldn't do this in a production app.
        let currency = Currency::default();
        let AccountTransaction {
            event,
            client,
            transaction_id,
            amount,
        } = value;

        let money = || -> anyhow::Result<Money> {
            let amount = amount.unwrap_or(Decimal::zero());

            Money::from_decimal(amount, currency.clone())
                .with_context(|| format!("invalid amount for {event} {transaction_id}"))
        };

        Ok(match event {
            TransactionType::Deposit => TransactionEvent::Deposit(Deposit {
                client,
                transaction_id,
                amount: money()?,
            }),
            TransactionType::Withdrawal => TransactionEvent::Withdrawal(Withdrawal {
                client,
                transaction_id,
                amount: money()?,
            }),
            TransactionType::Dispute => TransactionEvent::Dispute(Dispute {
                client,
                transaction_id,
            }),
            TransactionType::Resolve => TransactionEvent::Resolve(Resolve {
                client,
                transaction_id,
            }),
            TransactionType::Chargeback => TransactionEvent::Chargeback(Chargeback {
                client,
                transaction_id,
            }),
        })
    }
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
