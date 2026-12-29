use crate::error::EngineError;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize, Serializer};
use std::fmt;
use std::fmt::{Display, Formatter};
use std::str::FromStr;

#[derive(Debug, Clone, Default)]
pub enum Currency {
    // NOTE: This is not best practice to presume the currency
    #[default]
    Gbp,
    Usd,
    Eur,
    Other(String, u32),
}

impl Currency {
    pub fn decimals(&self) -> u32 {
        match self {
            Currency::Other(_, d) => *d,
            _ => 4,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(try_from = "String")]
pub struct Money(pub i64, pub Currency);

impl Serialize for Money {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_i64(self.0)
    }
}

impl FromStr for Money {
    type Err = EngineError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // This is bad practice, we should use the correct currency code here
        let currency = Currency::default();

        let mut amount = Decimal::from_str_exact(s.trim())
            .map_err(|e| EngineError::Other(format!("invalid amount {s:?}: {e}")))?
            .normalize();

        if amount.scale() > currency.decimals() {
            return Err(EngineError::PrecisionError(
                format!("{currency:?}"),
                amount.scale(),
            ));
        }

        // Scale to the currency's precision; the mantissa is then the minor-unit amount.
        amount.rescale(currency.decimals());

        i64::try_from(amount.mantissa())
            .map(|m| Money(m, currency))
            .map_err(|_| EngineError::Other(format!("amount too large: {s}")))
    }
}

impl TryFrom<String> for Money {
    type Error = EngineError;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        s.parse()
    }
}

impl Display for Money {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", Decimal::new(self.0, self.1.decimals()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn minor(s: &str) -> Result<i64, String> {
        s.parse::<Money>().map(|m| m.0).map_err(|e| e.to_string())
    }

    #[test]
    fn scales_to_currency_precision() {
        assert_eq!(minor("1"), Ok(1_0000));
        assert_eq!(minor("1.5"), Ok(1_5000));
        assert_eq!(minor("1.2345"), Ok(1_2345));
        assert_eq!(minor(" 0.0001 "), Ok(1));
        assert_eq!(minor("-2.50"), Ok(-2_5000));
    }

    #[test]
    fn trailing_zeros_beyond_precision_are_accepted() {
        assert_eq!(minor("1.23450000"), Ok(12_345));
    }

    #[test]
    fn too_many_decimal_places_is_an_error() {
        assert!(matches!(
            "1.23456".parse::<Money>(),
            Err(EngineError::PrecisionError(ref c, 5)) if c == "Gbp"
        ));
    }

    #[test]
    fn overflow_is_an_error() {
        assert!(minor("922337203685477.5808").is_err());
        assert_eq!(minor("922337203685477.5807"), Ok(i64::MAX));
    }

    #[test]
    fn display_round_trips() {
        assert_eq!("1.5".parse::<Money>().unwrap().to_string(), "1.5000");
    }
}
