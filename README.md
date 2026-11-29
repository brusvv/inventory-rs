# Inventory RS

Independent, self-hosted inventory and finance application built with Rust, PostgreSQL and React.

> Status: early foundation / catalog MVP. No production data has been imported. No Google Sheets or Apps Script integration is configured.

## Product direction

Inventory RS is a standalone replacement for the Google Sheets + Apps Script inventory system. PostgreSQL is the source of truth. The initial deployment target is a single VPS using Docker Compose.

## Current implementation

- Rust workspace with Axum API and separate worker process.
- PostgreSQL schema and versioned SQLx migrations.
- Exact-decimal money primitives and a deterministic FIFO allocation primitive.
- Product catalog API: create/list products and create/list separately stocked variants.
- Product variant attributes: diameter, thickness, shape, material, foam presence and pieces per pack.
- Argon2 password hashing, one-time owner bootstrap and revocable bearer sessions.
- React login screen and catalog UI; access tokens are kept in memory only.
- Docker Compose development topology and GitHub Actions CI.

The catalog API uses bearer sessions and a one-time first-owner bootstrap. Compose still binds all published ports to loopback. Do not expose it publicly until authorization, rate limiting and production security hardening are complete.

## Server resource planning

For a single-VPS Docker Compose deployment (PostgreSQL, API, worker, web and Caddy), use these as **initial planning estimates**, not measured capacity guarantees:

| Profile | CPU | RAM | SSD/NVMe | Intended use |
|---|---:|---:|---:|---|
| Minimum | 2 vCPU | 4 GB | 40 GB | One/few users, light traffic, small catalogue; limited headroom for maintenance and reports |
| Recommended | 4 vCPU | 8 GB | 80 GB | Comfortable starting point for normal daily use, background jobs and database growth |
| Growth headroom | 8 vCPU | 16 GB | 160 GB+ | More concurrent users, heavier reports/replay jobs or a larger operational history |

The recommended profile is the sensible target for the complete application, rather than the current early MVP alone. The minimum profile is suitable for a trial or low-load start and may need tuning. Actual requirements depend on concurrent users, transaction volume, report complexity, backup retention and database size. Keep backups off the VPS (or on separately provisioned storage); do not count the only database disk as a backup destination. Leave free disk space for PostgreSQL maintenance, migrations, Docker image updates and temporary backup/restore operations. Monitor CPU, memory, disk usage and PostgreSQL growth after launch; scale based on observed metrics. See [deployment and resource requirements](docs/DEPLOYMENT_REQUIREMENTS.md) for assumptions and sizing notes.

## Architecture

The initial topology is a modular monolith, not microservices:

- **Backend:** Rust, Tokio, Axum, SQLx, Serde.
- **Database:** PostgreSQL.
- **Frontend:** React, TypeScript, Vite.
- **Deployment:** Docker Compose, Caddy.
- **Background work:** separately deployable Rust worker; job processing is not implemented yet.

Domain and application layers must not depend on HTTP, SQLx or UI details.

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
deploy/                 local and VPS deployment
```

## Local development

See [Local development](docs/LOCAL_DEVELOPMENT.md) and the [initial API contract](docs/API.md).

Quick start:

```bash
cp .env.example .env
docker compose --env-file .env -f deploy/docker-compose.yml up --build -d
```

Open http://127.0.0.1:8081.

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

These are target invariants; not all are implemented yet.

## Data migration policy

Migration from the old spreadsheet is intentionally out of scope until the new application and its business rules pass acceptance. Given the small dataset, the preferred path is:

- manually recreate product/catalog reference data;
- enter opening stock with a documented opening valuation;
- recreate only open supplies/orders that still matter operationally;
- import historical transactions only when required for cost basis or financial reporting;
- use a validated CSV/JSON staging import, dry-run reconciliation and explicit commit for any bulk transfer.

No live import is implemented.

## Roadmap

See [ROADMAP](docs/ROADMAP.md), [Architecture](docs/ARCHITECTURE.md), [Database Schema](docs/DATABASE_SCHEMA.md), [FIFO Specification](docs/FIFO_SPECIFICATION.md), [Money Specification](docs/MONEY_SPECIFICATION.md), and [Domain Decisions](docs/DOMAIN_DECISIONS.md).
