# FIFO Engine Specification

Status: foundational contract. Algorithms must be implemented only after the unresolved policies below are decided.

## 1. Goals

Provide deterministic, auditable inventory cost allocation across receipts, sales, returns, historical postings and replay. The engine must return the same allocations for the same ordered inputs and policy version.

## 2. Core vocabulary

- **Movement:** immutable posted change in physical or available stock.
- **Cost layer:** quantity and unit cost introduced by an accepted receipt or an explicit opening-balance operation.
- **Allocation:** consumption of a specific cost layer by a specific outbound movement/order item.
- **Generation:** immutable complete set of allocations for a known ledger watermark and policy version.
- **Replay:** candidate rebuild of allocations after a valid historical change; activate only after reconciliation.

## 3. Ordering

FIFO is based on a documented ordering key, not database row order. Candidate key components:
1. business date;
2. business/event timestamp where available;
3. source document sequence or explicit operator sequence;
4. stable movement identifier as final deterministic tie-breaker.

The final choice must be approved before historical import. Record timezone and policy version with each replay generation. Ledger sequence records posting order; it is not automatically a substitute for historical business order.

## 4. Allocation

For an outbound quantity Q:
1. Lock the stock scope and relevant cost layers in a deterministic order.
2. Select eligible layers in FIFO order.
3. Allocate min(remaining demand, layer remaining quantity) from each layer.
4. Persist allocation quantity, unit cost and extended cost.
5. Reject if eligible stock is insufficient (unless an approved explicit UNKNOWN/FREE or backorder policy applies).
6. Persist movement, allocation, balance projection and audit data in one transaction or activate a replay generation atomically.

Known, free and unknown cost states are distinct. Unknown cost cannot silently become zero. FREE is a legitimate zero-cost state only when explicitly recorded.

## 5. Returns

A return references the original order item and original allocations by stable IDs. It restores the original cost layer/basis. It must not allocate against the currently newest FIFO layer and must not depend on a mutable "current run" identifier. Duplicate returns are prevented with idempotency and quantity limits.

First release scope is complete returns. Partial returns are a later business-rule extension; schema and identifiers must not preclude them.

## 6. Historical transactions and replay

Backdated posting is validated against closed periods. A historical sale changes the candidate chronological allocation set for the affected scope. Rebuild in isolation, produce a reconciliation report, verify non-negative quantities and cost invariants, and activate via a short transaction. Keep previous generations for audit and recovery.

A replay must be repeatable and crash-safe. A failed candidate never replaces the active generation. Recovery resumes or discards the candidate according to explicit state; no partially written candidate is visible as active.

## 7. Concurrency

All stock-changing commands for a variant follow a single lock order. Use SERIALIZABLE isolation or explicit row locks with constraints; benchmark and select a policy. Handle serialization failures/deadlocks with bounded retry and idempotency. Always re-check stock after acquiring locks.

## 8. Required invariants

- No allocation exceeds demand or layer remaining quantity.
- Sum of allocations equals posted outbound quantity.
- Cost layer remaining quantity never becomes negative.
- Returned quantity never exceeds the unreturned quantity from original allocations.
- Return cost equals the cost restored from original allocations.
- Exactly one active FIFO generation exists per replay scope.
- A failed replay cannot change the active generation.
- Replaying the same input and policy creates equivalent allocation results.
- Reconciliation of layers and allocations agrees with the movement ledger.
- No unexplained negative stock or implicit conversion of unknown cost to zero.

## 9. Golden acceptance scenarios

1. Two receipts at different costs; sale consumes oldest first.
2. Sale spans several layers.
3. Return after unrelated later stock operations restores original cost.
4. Historical sale inserted before a later sale causes deterministic replay.
5. Two concurrent sales compete for the final available units; one is rejected or safely serialized.
6. Duplicate request retry creates one movement only.
7. Candidate replay failure leaves active generation unchanged.
8. UNKNOWN and FREE layers remain distinguishable in balances and reports.
9. Equal business timestamps resolve identically every run.
10. Closed-period backdated sale is rejected unless an authorized reopen/restatement flow is used.

## 10. Unresolved policy decisions

- Exact tie-break rule for equal business dates/timestamps.
- Whether all product variants use integer pieces or some require fractional units.
- How unknown-cost stock is allowed to be sold and valued.
- How procurement shipping and partner discounts are apportioned to layers.
- Whether manual movements can be backdated and by whom.
- Whether historical corrections require approval and dual control.
