# Implementation Roadmap

Status: foundation and first catalog vertical slice. No production or data-import acceptance has been claimed.

## Phase 0 — Specification

- [x] Establish product boundary and modular monolith direction.
- [x] Define initial Rust workspace layout.
- [x] Document logical database model.
- [x] Document FIFO invariants and golden scenarios.
- [x] Document money rules and known control example.
- [x] Create domain decision register and questionnaire.
- [ ] Confirm unresolved business policies.
- [ ] Review architecture and approve ADRs.

**Exit gate:** approved domain decisions; no implementation depends on guessed accounting or historical FIFO semantics.

## Phase 1 — Repository and engineering foundation

- [x] Cargo workspace and crate manifests.
- [x] Minimal Axum API with health/readiness.
- [x] PostgreSQL connection pool and versioned SQLx migrations.
- [x] React + TypeScript + Vite web shell.
- [x] Docker Compose local development topology.
- [x] Formatting, linting and unit tests in GitHub Actions.
- [x] Configuration validation and structured logging.
- [x] PostgreSQL-backed migration and HTTP smoke test in CI — migrations and catalog create/list/validation scenarios passed.
- [ ] OpenAPI generation and versioning.
- [x] Argon2 password hashing, first-owner bootstrap, bearer login/logout and session revocation.
- [ ] Role-based permission enforcement, user management and login rate limiting.

**Exit gate:** one documented command starts the stack; CI verifies a clean database migration and catalog API; first-owner setup is secure.

## Phase 2 — Domain Core

- [x] Currency and exact-decimal Money value objects.
- [x] Product and separately stocked ProductVariant types.
- [x] Deterministic FIFO allocator as a pure function.
- [x] Commission arithmetic for BUYER and SELLER payer cases.
- [x] Initial unit tests for money, currency, FIFO and variant validation.
- [ ] Domain IDs, Quantity and business date/time types.
- [ ] Inventory movement model.
- [ ] Cost layer and FIFO allocation persistence contracts.
- [ ] Approved rounding policy and boundary tests.
- [ ] Property-based tests and golden fixtures.

**Exit gate:** FIFO and money rules are approved and tested without HTTP or database dependencies.

## Phase 3 — Persistence and transactional use cases

- [ ] PostgreSQL repositories separated from HTTP handlers.
- [ ] Atomic receipt posting.
- [ ] Atomic sale posting.
- [ ] Idempotency middleware and command records.
- [ ] Concurrency strategy and retry policy.
- [ ] Audit event persistence.
- [ ] Reconciliation queries.

**Exit gate:** parallel sale tests prove no oversell and retries do not duplicate operations.

## Phase 4 — Product and procurement workflows

- [x] Product list/create API.
- [x] Product variant list/create API.
- [x] Product catalogue UI and variant editor.
- [x] Typed variant fields for diameter, thickness, shape, material, foam presence and pieces per pack.
- [x] Product update/archive and optimistic concurrency.
- [x] Supplier management API (create/list/update/archive with optimistic concurrency). UI integration remains pending.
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

- [x] Initial commission arithmetic for BUYER and SELLER payer cases.
- [ ] Versioned commission and discount rules.
- [ ] Approved money rounding policy.
- [ ] Financial journal and chart of accounts.
- [ ] Revenue, COGS and profit projections.
- [ ] Period closure and snapshots.
- [ ] Finance reports and reconciliation.

**Exit gate:** known BUYER/SELLER examples and all approved accounting cases reconcile.

## Phase 7 — User interface

- [x] Login screen and in-memory bearer session.
- [ ] Role-based authorization and user management.
- [ ] Dashboard.
- [x] Initial product catalogue and variant editor.
- [ ] Supplies workspace.
- [ ] Orders and returns.
- [ ] Warehouse ledger and FIFO trace.
- [ ] Finance dashboard.
- [ ] Audit and settings.

**Exit gate:** end-to-end workflows can be performed in the UI without direct DB access.

## Phase 8 — Backup, deployment and operations

- [x] Local Docker Compose topology.
- [x] Loopback-only host port binding for the unauthenticated development build.
- [ ] Encrypted off-host backups.
- [ ] Restore into a disposable environment.
- [ ] Backup verification and retention dry-run.
- [ ] VPS deployment after authentication and security hardening.
- [ ] TLS, security headers and health checks.
- [ ] Upgrade and rollback procedure.
- [x] Initial VPS resource sizing guidance (planning estimates; pending real workload benchmarks).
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
