//! Amounts in a currency.

use crate::CurrencyCode;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::fmt;

/// An amount in a currency. Serialized as `{ "amount": 0.0116, "currency": "EUR" }`, the amount
/// a JSON number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct Money {
    /// The amount, in units of the currency (not cents), with as many decimals as needed.
    #[serde(with = "rust_decimal::serde::float")]
    #[cfg_attr(feature = "typescript", tsify(type = "number"))]
    pub amount: Decimal,
    /// The currency, as an ISO 4217 code.
    pub currency: CurrencyCode,
}

/// Amounts of two currencies were meant to be added or compared.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CurrencyMismatch {
    /// The currency of the first amount.
    pub left: CurrencyCode,
    /// The currency of the other amount.
    pub right: CurrencyCode,
}

impl fmt::Display for CurrencyMismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} and {} amounts can't be added", self.left, self.right)
    }
}

impl std::error::Error for CurrencyMismatch {}

impl Money {
    /// An amount of `amount` units of `currency`.
    pub fn new(amount: Decimal, currency: CurrencyCode) -> Self {
        Self { amount, currency }
    }

    /// No money, in `currency`.
    pub fn zero(currency: CurrencyCode) -> Self {
        Self::new(Decimal::ZERO, currency)
    }

    /// The sum of two amounts of the same currency.
    pub fn checked_add(self, other: Money) -> Result<Money, CurrencyMismatch> {
        if self.currency != other.currency {
            return Err(CurrencyMismatch {
                left: self.currency,
                right: other.currency,
            });
        }
        Ok(Money::new(self.amount + other.amount, self.currency))
    }

    /// This amount times a plain number (a quantity, a duration).
    pub fn times(self, factor: Decimal) -> Money {
        Money::new(self.amount * factor, self.currency)
    }

    /// Whether the amount is below zero.
    pub fn is_negative(&self) -> bool {
        self.amount.is_sign_negative() && !self.amount.is_zero()
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.amount.normalize(), self.currency)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::prelude::FromPrimitive;
    use std::str::FromStr;

    fn dec(text: &str) -> Decimal {
        Decimal::from_str(text).unwrap()
    }

    #[test]
    fn money_is_an_object_with_a_number_and_a_currency() {
        let price = Money::new(dec("0.0116"), CurrencyCode::EUR);
        let json = serde_json::to_string(&price).unwrap();
        assert_eq!(json, r#"{"amount":0.0116,"currency":"EUR"}"#);
        assert_eq!(serde_json::from_str::<Money>(&json).unwrap(), price);
    }

    #[test]
    fn amounts_read_from_json_numbers_are_the_decimals_written() {
        for text in ["0.0116", "0.00013", "2.508", "1234567.89", "0.0000089"] {
            let json = format!(r#"{{"amount":{text},"currency":"USD"}}"#);
            let money: Money = serde_json::from_str(&json).unwrap();
            assert_eq!(money.amount, dec(text), "{text}");
        }
    }

    #[test]
    fn only_amounts_of_one_currency_are_added() {
        let a = Money::new(dec("0.10"), CurrencyCode::EUR);
        let b = Money::new(dec("0.20"), CurrencyCode::EUR);
        assert_eq!(a.checked_add(b).unwrap().amount, dec("0.30"));
        let usd = Money::new(dec("1"), CurrencyCode::USD);
        let err = a.checked_add(usd).unwrap_err();
        assert_eq!(
            (err.left, err.right),
            (CurrencyCode::EUR, CurrencyCode::USD)
        );
    }

    #[test]
    fn sums_do_not_depend_on_their_order() {
        // 0.1 + 0.2 is the classic float surprise.
        let tenth = Money::new(dec("0.1"), CurrencyCode::EUR);
        let fifth = Money::new(dec("0.2"), CurrencyCode::EUR);
        assert_eq!(tenth.checked_add(fifth).unwrap().amount, dec("0.3"));
        assert_ne!(0.1_f64 + 0.2_f64, 0.3_f64);
        let parts: Vec<Money> = (0..1000)
            .map(|n| {
                Money::new(
                    Decimal::from_f64(0.001 * (n % 7) as f64).unwrap(),
                    CurrencyCode::EUR,
                )
            })
            .collect();
        let forward = parts
            .iter()
            .try_fold(Money::zero(CurrencyCode::EUR), |sum, m| sum.checked_add(*m))
            .unwrap();
        let backward = parts
            .iter()
            .rev()
            .try_fold(Money::zero(CurrencyCode::EUR), |sum, m| sum.checked_add(*m))
            .unwrap();
        assert_eq!(forward, backward);
    }

    #[test]
    fn money_shows_without_trailing_zeros() {
        assert_eq!(
            Money::new(dec("1.2300"), CurrencyCode::EUR).to_string(),
            "1.23 EUR"
        );
        assert_eq!(
            Money::new(dec("0.0116"), CurrencyCode::USD).to_string(),
            "0.0116 USD"
        );
        assert!(Money::new(dec("-0.01"), CurrencyCode::EUR).is_negative());
        assert!(!Money::zero(CurrencyCode::EUR).is_negative());
    }
}
