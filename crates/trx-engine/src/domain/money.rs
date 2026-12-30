use crate::error::EngineError;
use rust_decimal::Decimal;
use serde::{Serialize, Serializer};
use std::cmp::Ordering;
use std::fmt;
use std::fmt::{Display, Formatter};
use std::ops::{AddAssign, SubAssign};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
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

impl Display for Currency {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Currency::Gbp => f.write_str("GBP"),
            Currency::Usd => f.write_str("USD"),
            Currency::Eur => f.write_str("EUR"),
            Currency::Other(code, _) => f.write_str(code),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Money(i64, Currency);

/// Amounts in different currencies can't be compared: `partial_cmp` returns `None`,
/// so `<`, `>`, `<=` and `>=` between them are all `false`.
impl PartialOrd for Money {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        if self.1 != other.1 {
            return None;
        }
        Some(self.0.cmp(&other.0))
    }
}

impl Money {
    pub fn new(amount: i64, currency: Currency) -> Self {
        Money(amount, currency)
    }

    pub fn amount_minor_units(&self) -> i64 {
        self.0
    }

    pub fn is_negative(&self) -> bool {
        self.0 < 0
    }

    pub fn currency(&self) -> Currency {
        self.1.clone()
    }

    pub fn currency_code(&self) -> String {
        self.1.to_string()
    }

    /// Converts a decimal amount into minor units of `currency`.
    /// Fails if it has more decimal places than the currency allows, or doesn't fit in an i64.
    pub fn from_decimal(amount: Decimal, currency: Currency) -> Result<Self, EngineError> {
        // Drop trailing zeros so e.g. 1.23450 is accepted for a 4dp currency.
        let mut scaled = amount.normalize();
        if scaled.scale() > currency.decimals() {
            return Err(EngineError::PrecisionError(
                format!("{currency:?}"),
                scaled.scale(),
            ));
        }

        // Scale to the currency's precision; the mantissa is then the minor-unit amount.
        scaled.rescale(currency.decimals());

        i64::try_from(scaled.mantissa())
            .map(|m| Money(m, currency))
            .map_err(|_| EngineError::Other(format!("amount too large: {amount}")))
    }
}

impl Default for Money {
    fn default() -> Self {
        Money(0, Currency::default())
    }
}

/// Serializes as a decimal string, e.g. `1.5000`, rather than in minor units.
impl Serialize for Money {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.collect_str(self)
    }
}

impl Display for Money {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", Decimal::new(self.0, self.1.decimals()))
    }
}

/// `+=` can't return an error, so mixing currencies or overflowing an i64 panics
/// rather than silently producing a wrong balance.
impl AddAssign for Money {
    fn add_assign(&mut self, other: Money) {
        assert_eq!(self.1, other.1, "cannot add {:?} to {:?}", other.1, self.1);
        self.0 = self
            .0
            .checked_add(other.0)
            .unwrap_or_else(|| panic!("money overflow adding {other} to {self}"));
    }
}

/// Same as `+=`: mixing currencies or overflowing an i64 panics.
impl SubAssign for Money {
    fn sub_assign(&mut self, other: Money) {
        assert_eq!(
            self.1, other.1,
            "cannot subtract {:?} from {:?}",
            other.1, self.1
        );
        self.0 = self
            .0
            .checked_sub(other.0)
            .unwrap_or_else(|| panic!("money overflow subtracting {other} from {self}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn money(s: &str) -> Result<Money, EngineError> {
        Money::from_decimal(Decimal::from_str_exact(s.trim()).unwrap(), Currency::Gbp)
    }

    fn minor(s: &str) -> Result<i64, String> {
        money(s).map(|m| m.0).map_err(|e| e.to_string())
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
            money("1.23456"),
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
        assert_eq!(money("1.5").unwrap().to_string(), "1.5000");
    }
}
