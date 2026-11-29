# Implementation Roadmap

See [ROADMAP.md](ROADMAP.md) for phases and acceptance gates. This document is the work breakdown used by issues and pull requests.

## Foundation backlog

### FND-01 — Domain boundary and workspace
Create the Cargo workspace, library crates and application packages. Keep domain independent from infrastructure.

### FND-02 — Shared domain primitives
Implement UUID newtypes, Currency, Money, Quantity, BusinessDate and domain errors. No floats for business quantities or money.

### FND-03 — Database bootstrap
Add PostgreSQL migrations, connection pool, transaction helper and migration checks.

### FND-04 — API bootstrap
Add Axum health/readiness, versioned route structure, configuration validation, request IDs and structured errors.

### FND-05 — Web bootstrap
Add React/TypeScript/Vite app shell, routing, API client generation and basic responsive layout.

### FND-06 — CI
Add formatting, clippy, Rust tests, frontend lint/tests/build and migration checks.

### FND-07 — Local deployment
Add Compose files for API, worker, web and PostgreSQL; health checks and persistent volumes.

### FND-08 — Observability and security baseline
Add structured logs, secret handling, password/session design, CSRF plan, headers and rate-limit plan.

## Definition of Done

A work item is complete only when:
- its behavior is specified;
- implementation and migrations are reviewed;
- relevant unit/integration/property tests pass;
- errors and audit behavior are covered;
- documentation is updated;
- no secrets or real user data are committed;
- CI passes on the branch.

## Non-goals for Foundation

- No Google API integration.
- No import of production data.
- No live writes into old Sheets.
- No production deployment.
- No guessed business rules for money, FIFO chronology or landed-cost allocation.
