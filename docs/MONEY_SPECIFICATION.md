# Money Engine Specification

Status: foundational contract. This defines precision and known business concepts; detailed accounting postings require a separate approved chart of accounts.

## 1. Representation

Never use binary floating point for money, exchange rates, commission rates or monetary totals. Use a decimal type in Rust and PostgreSQL NUMERIC. Currency is part of every monetary value; values of different currencies cannot be added without an explicit exchange-rate operation.

Prefer a currency-aware Money value object. Define scale/rounding policy per currency and operation. Do not convert to integer minor units until currency and rounding policy are explicit.

## 2. Existing business rules to preserve

Known current Dots Inventory model:
- goods amount is the amount attributable to goods before discount and marketplace commission;
- commission payer is BUYER or SELLER;
- seller-borne commission reduces seller proceeds, not buyer payable;
- buyer-borne commission increases buyer payable, not seller revenue;
- seller discount reduces seller revenue;
- COGS comes from FIFO allocation, not an average-cost approximation.

For the buyer-pays commission case:
`buyer_payable = goods_amount + commission_amount - seller_discount`
`seller_revenue = goods_amount - seller_discount`

For seller-pays commission:
`buyer_payable = goods_amount - seller_discount`
`seller_revenue = goods_amount - seller_discount - commission_amount`

Profit before any other expenses:
`seller_profit = seller_revenue - fifo_cogs`

Commission must be represented separately and must not be counted as seller income when buyer pays it.

## 3. Decimal and rounding policy

Use decimal arithmetic end-to-end. Define:
- accepted input scale;
- calculation precision;
- rounding mode;
- rounding point (per item, per line, per order, settlement);
- residual-cent allocation policy where a total discount/fee is distributed across lines.

The example 10.075 must be included in unit tests. Do not assume banker’s rounding or half-up without explicit product/accounting approval. Round only at defined posting boundaries; store unrounded intermediate values if needed for reproducibility.

## 4. Discount and procurement cost allocation

Distinguish:
- seller discount on a sale;
- partner discount on procurement;
- shipping/delivery cost;
- platform commission.
They are not interchangeable fields.

Procurement discount and inbound shipping may be apportioned into FIFO unit cost, but the allocation basis must be specified (goods value, quantity, weight or manual per-line assignment). Persist both source totals and resulting line/layer costs so calculations can be audited.

## 5. Required examples

Known control example from prior project:
- goods = 300.00
- commission = 10% = 30.00
- FIFO COGS = 105.00
- seller discount = 0

Expected BUYER-payer case: buyer payable 330.00, seller revenue 300.00, seller profit 195.00.
Expected SELLER-payer case: buyer payable 300.00, seller revenue 270.00, seller profit 165.00.

Additional tests required:
- zero and 100% commission;
- discount greater than zero;
- line-level rounding and residual allocation;
- 10.075 rounding boundary;
- currencies with zero, two and three fractional digits;
- large values and overflow/scale validation.

## 6. Unresolved policy decisions

- Rounding mode and posting boundary.
- Currency/currencies supported in first release.
- Whether commission rate is stored as percentage or basis points and its effective-date history.
- Discount allocation across order lines.
- Procurement landed-cost allocation for delivery and partner discounts.
- Treatment and visibility of taxes, refunds and payment fees.
- Chart of accounts and balanced posting rules.
