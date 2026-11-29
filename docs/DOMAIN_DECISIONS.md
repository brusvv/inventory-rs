# Domain Decisions Register

This file tracks decisions that must be explicit before implementation. Status values: OPEN, PROPOSED, APPROVED, DEFERRED.

| ID | Topic | Current proposal | Status |
|---|---|---|---|
| DD-001 | Initial deployment model | Modular monolith, one VPS, Docker Compose | PROPOSED |
| DD-002 | Source of truth | PostgreSQL only | PROPOSED |
| DD-003 | Quantity precision | Explicit per variant; default integer pieces, configurable scale | OPEN |
| DD-004 | Currency | Currency-aware amounts; determine initial currencies | OPEN |
| DD-005 | Money rounding | Decimal arithmetic; choose rounding mode and posting boundaries | OPEN |
| DD-006 | FIFO order | Business date/time + documented deterministic tie-break | OPEN |
| DD-007 | Unknown cost | Explicit UNKNOWN state, not zero; define sale/valuation policy | OPEN |
| DD-008 | Free stock | Explicit FREE zero-cost layer | PROPOSED |
| DD-009 | Inbound landed cost | Separate goods, delivery and partner discount; approve allocation basis | OPEN |
| DD-010 | Commission payer | BUYER or SELLER, separate treatment | PROPOSED |
| DD-011 | Negative stock | Reject in first release | PROPOSED |
| DD-012 | Historical posting | Candidate replay; enforce closed period rules | PROPOSED |
| DD-013 | Returns | First release full returns; original allocations are source of restored cost | PROPOSED |
| DD-014 | Period reopening | Append audit event; never erase old close snapshot | PROPOSED |
| DD-015 | User model | RBAC from start; initial owner account | PROPOSED |
| DD-016 | Timezone | Explicit IANA timezone in settings, separate from server UTC | OPEN |
| DD-017 | Warehouses | Single logical warehouse initially; model allows future extension | OPEN |
| DD-018 | Backup target | Encrypted off-host backup plus verified restore | PROPOSED |
| DD-019 | Procurement discount allocation | Value-based proportional allocation as candidate only; confirm | OPEN |
| DD-020 | Product options | Variant-specific attributes and pack/piece distinction | PROPOSED |

No OPEN decision may be silently converted into implementation behavior. Update this register with rationale and test cases when a decision is approved.
