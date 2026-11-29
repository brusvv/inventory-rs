# Implementation Roadmap

Status: foundation plan; no runtime or production acceptance has been claimed.

## Phase 0 — Specification (current)

- [x] Establish product boundary and modular monolith direction.
- [x] Define initial Rust workspace layout.
- [x] Document logical database model.
- [x] Document FIFO invariants and golden scenarios.
- [x] Document money rules and known control example.
- [ ] Confirm unresolved business policies.
- [ ] Review architecture and approve ADRs.

**Exit gate:** approved domain decisions; no implementation depends on guessed accounting or historical FIFO semantics.

## Phase 1 — Repository and engineering foundation

- [ ] Cargo workspace and crate manifests.
- [ ] Minimal Axum API with health/readiness.
- [ ] PostgreSQL connection pool and first SQLx migration.
- [ ] React + TypeScript + Vite web shell.
- [ ] Docker Compose for local development.
- [ ] Formatting, linting and tests in GitHub Actions.
- [ ] Configuration validation and structured logging.
- [ ] OpenAPI generation and versioning.

**Exit gate:** one documented command starts the stack; CI passes; migration applies to an empty database.

## Phase 2 — Domain Core

- [ ] Domain IDs, Money, Currency, Quantity and business date/time types.
- [ ] Inventory movement model.
- [ ] Cost layers and FIFO allocations.
- [ ] Deterministic FIFO allocator as a pure function.
- [ ] Money engine formulas with approved rounding.
- [ ] Property-based tests and golden fixtures.

**Exit gate:** FIFO and money engine tests pass without HTTP or database dependencies.

## Phase 3 — Persistence and transactional use cases

- [ ] PostgreSQL repositories.
- [ ] Atomic receipt posting.
- [ ] Atomic sale posting.
- [ ] Idempotency records.
- [ ] Concurrency strategy and retry policy.
- [ ] Audit event persistence.
- [ ] Reconciliation queries.

**Exit gate:** parallel sale tests prove no oversell and retries do not duplicate operations.

## Phase 4 — Product and procurement workflows

- [ ] Product catalogue and variants.
- [ ] Supplier management.
- [ ] Supply drafts and lifecycle.
- [ ] Multiple shipments per supply.
- [ ] Receipt acceptance and layer creation.
- [ ] Historical supply support.
- [ ] Full edit/cancel rules and audit.

**Exit gate:** complete supply-to-stock flow accepted.

## Phase 5 — Orders, shipping and returns

- [ ] Order drafts and posting.
- [ ] FIFO allocations on sale.
- [ ] Shipment tracking.
- [ ] Full returns referencing original allocations.
- [ ] Historical sales and candidate replay.
- [ ] Period guard.
- [ ] Recovery and fault-injection tests.

**Exit gate:** receipt -> sale -> shipment -> return preserves quantity and original cost.

## Phase 6 — Finance

- [ ] Commission and discount rules.
- [ ] Money rounding policy.
- [ ] Financial journal and chart of accounts.
- [ ] Revenue, COGS and profit projections.
- [ ] Period closure and snapshots.
- [ ] Finance reports and reconciliation.

**Exit gate:** known BUYER/SELLER examples and all approved accounting cases reconcile.

## Phase 7 — User interface

- [ ] Authentication and roles.
- [ ] Dashboard.
- [ ] Products and product detail.
- [ ] Supplies workspace.
- [ ] Orders and returns.
- [ ] Warehouse ledger and FIFO trace.
- [ ] Finance dashboard.
- [ ] Audit and settings.

**Exit gate:** end-to-end workflows can be performed in the UI without direct DB access.

## Phase 8 — Backup, deployment and operations

- [ ] Encrypted off-host backups.
- [ ] Restore into a disposable environment.
- [ ] Backup verification and retention dry-run.
- [ ] VPS Compose deployment.
- [ ] TLS, security headers and health checks.
- [ ] Upgrade and rollback procedure.
- [ ] Operational documentation.

**Exit gate:** successful restore drill and repeatable clean deployment.

## Phase 9 — Data onboarding and release

Data migration is deliberately deferred until product acceptance.

- [ ] Choose manual re-entry or staged CSV/JSON import per data category.
- [ ] Build staging/import validator if useful.
- [ ] Dry-run reconciliation.
- [ ] Explicit data acceptance.
- [ ] Production cutover and backup.
- [ ] Release 1.0 gate.

**Exit gate:** all balances, open supplies, cost layers, orders and financial totals are independently reconciled.

## Backlog after initial release

- SUPPLY_CORRECTION and compensating inbound cost changes.
- Partial returns (schema should already support future extension).
- Duplicate historical document detection.
- Selective document/movement import-export.
- Advanced backup retention and scheduled restore drills.
- Multi-warehouse and multi-entity support.
