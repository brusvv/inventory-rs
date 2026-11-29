# Domain Decision Questionnaire

We will settle these before the relevant engine behavior is implemented. Existing records and code must not be treated as approval of an unstated policy.

## A. Products and quantities

1. Are all stocked quantities ultimately counted as individual pieces, even when purchased in packs?
2. Can a product variant ever be fractional (weight, length, volume), or should fractional quantity support be deferred?
3. Do variant attributes such as diameter, thickness, shape, material and foam remain free-form attributes, or should any become searchable typed fields?

## B. Currency and money

4. Is RUB the only currency required for version 1?
5. Should monetary values be stored to 2 decimals for posted accounting records while supporting greater precision for unit costs and allocations?
6. Which rounding rule should apply at posting boundaries: HALF_UP or HALF_EVEN? Should order totals be rounded per line or once at the total?
7. Are tax and payment-processing fees out of scope for the first release?

## C. FIFO chronology and cost

8. For a historical event, should FIFO order use business date first, then timestamp, then a manually assigned sequence? How should ties be resolved?
9. Should a layer with UNKNOWN cost be blocked from sale, or may it be sold with unknown profit pending correction?
10. Is FREE a valid explicitly recorded cost state?
11. How should shipping and partner discounts be distributed across items: proportional to goods value, quantity, manual allocation, or configurable per supply?
12. Can a manual stock increase create a cost layer, and what cost states are allowed?

## D. Orders and commission

13. Confirm the existing rule: BUYER commission increases buyer payable but does not increase seller revenue; SELLER commission reduces seller revenue.
14. Is commission rate always an order-level percentage, or can it differ by item?
15. Is the discount always seller-funded? Can one order have both seller and platform discounts?
16. Is full return sufficient for first release, with partial return explicitly deferred?

## E. Workflow and periods

17. Do you need one warehouse only in version 1?
18. What IANA timezone should drive business dates and period boundaries?
19. May an administrator reopen a closed period, or must a correcting entry be posted in the next open period?
20. Which users/roles are needed initially: owner only, or owner + operator + viewer?

## F. Product operations

21. Do you need attachments (invoices, screenshots, tracking documents) in version 1?
22. Should the app provide CSV/XLSX export from the first release?
23. Are barcode scanning, marketplaces and external APIs out of scope initially?

## Recording decisions

Answer only what you know. Unknown answers remain OPEN and will not be hardcoded into business logic. Each approved decision will be added to `DOMAIN_DECISIONS.md` with rationale and test cases.
