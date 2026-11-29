# Inventory RS

Independent, self-hosted inventory and finance application built with Rust and PostgreSQL.

> Status: foundation / architecture phase. No production data has been imported. No migration from Google Sheets is part of this phase.

## Product direction

Inventory RS replaces the Google Sheets + Apps Script implementation with a standalone application. PostgreSQL is the sole source of truth. The first deployment target is a single VPS using Docker Compose.

## Architecture

- **Backend:** Rust, Tokio, Axum, SQLx, Serde.
- **Database:** PostgreSQL.
- **Frontend:** React, TypeScript, Vite, Tailwind CSS, shadcn/ui.
- **API contract:** OpenAPI.
- **Deployment:** Docker Compose, Caddy.
- **Background work:** a separately deployable Rust worker, initially using PostgreSQL-backed jobs.
- **Testing:** Rust unit, integration, property-based and database-backed tests; frontend tests; CI.

The initial topology is a modular monolith, not microservices. Domain and application layers must not depend on HTTP, SQLx or UI details.

## Repository layout

```text
apps/
  api/                 Rust HTTP API
  worker/              background jobs
  web/                 React application
crates/
  domain/              domain types and invariants
  application/         use cases and ports
  infrastructure/      PostgreSQL and external adapters
  fifo-engine/         FIFO allocation and replay
  money-engine/        exact money arithmetic
  inventory-engine/    stock movements and balances
  finance-engine/      commissions, discounts and profit
  audit/               audit events
  backup/              backup and restore orchestration
  import-export/       neutral data exchange formats
  shared/              cross-cutting primitives only
migrations/             PostgreSQL migrations
docs/                   architecture and specifications
tests/                  fixtures and acceptance suites
deploy/                 local and VPS deployment
```

## Core invariants

1. PostgreSQL is the only authoritative source of business state.
2. Posted inventory movements are immutable. Corrections use compensating movements.
3. Every stock movement has a stable ID and deterministic ledger sequence.
4. FIFO allocations point to the exact cost layers they consume.
5. A return restores the cost basis of the original allocation; it does not use today's average cost.
6. Stock availability is checked and reserved/consumed transactionally; concurrent requests cannot oversell.
7. Money is never represented as binary floating point.
8. Business dates, event timestamps and accounting periods are separate concepts.
9. Posted financial and inventory records are auditable.
10. Mutating API operations support idempotency.
11. Historical replay is deterministic and activated atomically only after validation.
12. Backup is not considered valid until integrity checks and a restore test succeed.

## Development status

See [ROADMAP](docs/ROADMAP.md), [Architecture](docs/ARCHITECTURE.md), [Database Schema](docs/DATABASE_SCHEMA.md), [FIFO Specification](docs/FIFO_SPECIFICATION.md) and [Money Specification](docs/MONEY_SPECIFICATION.md).

## Local development

The exact local bootstrap commands will be documented with the Foundation implementation. Do not point this repository at production data yet.

## Data migration policy

Migration is intentionally out of scope until the new application and its business rules pass acceptance. The preferred future path is a validated CSV/JSON export into staging tables, followed by dry-run reconciliation and an explicit import. Given the currently small dataset, manual re-entry may be simpler for reference/catalog data, while transactional histories should only be re-entered from verified source records.
