//! Core entities, value objects and invariants. No infrastructure dependencies.
#![forbid(unsafe_code)]

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// ISO 4217 code. Validation is intentionally limited to code shape here;
/// supported currencies and minor-unit policy live in application settings.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Currency(String);

impl Currency {
    pub fn new(code: impl Into<String>) -> Result<Self, MoneyError> {
        let code = code.into().to_ascii_uppercase();
        if code.len() != 3 || !code.chars().all(|c| c.is_ascii_uppercase()) {
            return Err(MoneyError::InvalidCurrency);
        }
        Ok(Self(code))
    }

    pub fn code(&self) -> &str {
        &self.0
    }
}

/// Exact decimal money amount with an explicit currency.
/// Rounding is not implicit: callers must choose and invoke a policy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Money {
    amount: Decimal,
    currency: Currency,
}

impl Money {
    pub fn new(amount: Decimal, currency: Currency) -> Self {
        Self { amount, currency }
    }

    pub fn amount(&self) -> Decimal {
        self.amount
    }

    pub fn currency(&self) -> &Currency {
        &self.currency
    }

    pub fn checked_add(&self, other: &Self) -> Result<Self, MoneyError> {
        self.ensure_same_currency(other)?;
        Ok(Self::new(self.amount + other.amount, self.currency.clone()))
    }

    pub fn checked_sub(&self, other: &Self) -> Result<Self, MoneyError> {
        self.ensure_same_currency(other)?;
        Ok(Self::new(self.amount - other.amount, self.currency.clone()))
    }

    fn ensure_same_currency(&self, other: &Self) -> Result<(), MoneyError> {
        if self.currency != other.currency {
            return Err(MoneyError::CurrencyMismatch);
        }
        Ok(())
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum MoneyError {
    #[error("currency must be a three-letter ISO-style code")]
    InvalidCurrency,
    #[error("cannot combine money values in different currencies")]
    CurrencyMismatch,
}

/// Stable product identity. Commercial and stock attributes belong to variants.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Product {
    pub id: uuid::Uuid,
    pub sku: Option<String>,
    pub name: String,
    pub brand: Option<String>,
    pub description: Option<String>,
}

/// A separately stocked/catalogued configuration of a product.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProductVariant {
    pub id: uuid::Uuid,
    pub product_id: uuid::Uuid,
    pub variant_code: String,
    pub name: String,
    pub diameter_mm: Option<Decimal>,
    pub thickness_mm: Option<Decimal>,
    pub shape: Option<String>,
    pub material: Option<String>,
    pub foam_present: Option<bool>,
    pub pieces_per_pack: Option<Decimal>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ProductError {
    #[error("product name must not be empty")]
    EmptyProductName,
    #[error("variant code and name must not be empty")]
    EmptyVariantIdentity,
    #[error("diameter and thickness must be positive when specified")]
    InvalidDimension,
    #[error("pieces per pack must be positive when specified")]
    InvalidPackSize,
}

impl Product {
    pub fn validate(&self) -> Result<(), ProductError> {
        if self.name.trim().is_empty() {
            return Err(ProductError::EmptyProductName);
        }
        Ok(())
    }
}

impl ProductVariant {
    pub fn validate(&self) -> Result<(), ProductError> {
        if self.variant_code.trim().is_empty() || self.name.trim().is_empty() {
            return Err(ProductError::EmptyVariantIdentity);
        }
        if self.diameter_mm.is_some_and(|value| value <= Decimal::ZERO)
            || self
                .thickness_mm
                .is_some_and(|value| value <= Decimal::ZERO)
        {
            return Err(ProductError::InvalidDimension);
        }
        if self
            .pieces_per_pack
            .is_some_and(|value| value <= Decimal::ZERO || value.fract() != Decimal::ZERO)
        {
            return Err(ProductError::InvalidPackSize);
        }
        Ok(())
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn adds_decimal_money_without_float_conversion() {
        let rub = Currency::new("rub").expect("valid currency code");
        let a = Money::new(Decimal::new(10075, 3), rub.clone());
        let b = Money::new(Decimal::new(25, 2), rub);
        let total = a.checked_add(&b).expect("same currency");
        assert_eq!(total.amount().to_string(), "10.325");
    }

    #[test]
    fn rejects_non_positive_variant_dimensions() {
        let variant = ProductVariant {
            id: uuid::Uuid::nil(),
            product_id: uuid::Uuid::nil(),
            variant_code: "6.5".to_owned(),
            name: "6,5 мм".to_owned(),
            diameter_mm: Some(Decimal::ZERO),
            thickness_mm: None,
            shape: None,
            material: None,
            foam_present: None,
            pieces_per_pack: Some(Decimal::from(40)),
        };
        assert_eq!(variant.validate(), Err(ProductError::InvalidDimension));
    }

    #[test]
    fn rejects_fractional_pack_contents() {
        let variant = ProductVariant {
            id: uuid::Uuid::nil(),
            product_id: uuid::Uuid::nil(),
            variant_code: "pack".to_owned(),
            name: "Pack".to_owned(),
            diameter_mm: None,
            thickness_mm: None,
            shape: None,
            material: None,
            foam_present: None,
            pieces_per_pack: Some(Decimal::new(405, 1)),
        };
        assert_eq!(variant.validate(), Err(ProductError::InvalidPackSize));
    }

    #[test]
    fn rejects_currency_mismatch() {
        let rub = Currency::new("RUB").expect("valid currency");
        let usd = Currency::new("USD").expect("valid currency");
        let a = Money::new(Decimal::ONE, rub);
        let b = Money::new(Decimal::ONE, usd);
        assert_eq!(a.checked_add(&b), Err(MoneyError::CurrencyMismatch));
    }
}
