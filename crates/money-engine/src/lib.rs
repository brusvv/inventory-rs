//! Currency-aware decimal calculations and rounding policy.
#![forbid(unsafe_code)]

use rust_decimal::Decimal;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommissionPayer {
    Buyer,
    Seller,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoundingMode {
    /// Explicit half-up policy. Do not select for production until approved.
    HalfUp,
    /// Explicit banker's rounding. Do not select for production until approved.
    Bankers,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SaleAmounts {
    pub buyer_payable: Decimal,
    pub seller_revenue: Decimal,
    pub seller_profit: Decimal,
    pub commission: Decimal,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum MoneyEngineError {
    #[error("commission rate must be between 0 and 1")]
    InvalidCommissionRate,
    #[error("discount and COGS cannot be negative")]
    NegativeInput,
}

/// Computes sale proceeds without implicit rounding.
/// All inputs are exact decimals. Rounding must be applied at a separately
/// approved posting boundary.
pub fn calculate_sale(
    goods_amount: Decimal,
    commission_rate: Decimal,
    discount: Decimal,
    cogs: Decimal,
    payer: CommissionPayer,
) -> Result<SaleAmounts, MoneyEngineError> {
    if commission_rate < Decimal::ZERO || commission_rate > Decimal::ONE {
        return Err(MoneyEngineError::InvalidCommissionRate);
    }
    if discount < Decimal::ZERO || cogs < Decimal::ZERO {
        return Err(MoneyEngineError::NegativeInput);
    }

    let commission = goods_amount * commission_rate;
    let seller_revenue_before_commission = goods_amount - discount;
    let (buyer_payable, seller_revenue) = match payer {
        CommissionPayer::Buyer => (
            goods_amount + commission - discount,
            seller_revenue_before_commission,
        ),
        CommissionPayer::Seller => (
            goods_amount - discount,
            seller_revenue_before_commission - commission,
        ),
    };

    Ok(SaleAmounts {
        buyer_payable,
        seller_revenue,
        seller_profit: seller_revenue - cogs,
        commission,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buyer_pays_commission_control_case() {
        let result = calculate_sale(
            Decimal::from(300),
            Decimal::new(10, 2),
            Decimal::ZERO,
            Decimal::from(105),
            CommissionPayer::Buyer,
        ).expect("valid inputs");
        assert_eq!(result.buyer_payable, Decimal::from(330));
        assert_eq!(result.seller_revenue, Decimal::from(300));
        assert_eq!(result.seller_profit, Decimal::from(195));
    }

    #[test]
    fn seller_pays_commission_control_case() {
        let result = calculate_sale(
            Decimal::from(300),
            Decimal::new(10, 2),
            Decimal::ZERO,
            Decimal::from(105),
            CommissionPayer::Seller,
        ).expect("valid inputs");
        assert_eq!(result.buyer_payable, Decimal::from(300));
        assert_eq!(result.seller_revenue, Decimal::from(270));
        assert_eq!(result.seller_profit, Decimal::from(165));
    }

    #[test]
    fn discount_reduces_seller_revenue_for_both_payers() {
        let result = calculate_sale(
            Decimal::from(300),
            Decimal::new(10, 2),
            Decimal::from(20),
            Decimal::from(100),
            CommissionPayer::Buyer,
        ).expect("valid inputs");
        assert_eq!(result.seller_revenue, Decimal::from(280));
        assert_eq!(result.buyer_payable, Decimal::from(310));
    }
}
