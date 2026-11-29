# Architecture Decision Record

Status: proposed foundation. Scope: first standalone release.

## 1. Product boundary

Inventory RS is a self-hosted inventory, purchasing, order and finance application. It must run without Google Sheets, Apps Script or a Google account. PostgreSQL is the only authoritative store. CSV/JSON import and export are edge adapters, not runtime dependencies.

The initial release is a **modular monolith**. One deployable API, one worker process and one PostgreSQL database may be deployed in the same Docker Compose project. Crate boundaries enforce separation without the operational cost of microservices.

## 2. Layering

- **domain:** entities, value objects, domain services, invariants and domain errors. No SQLx, Axum, filesystem or UI dependencies.
- **application:** use cases, transaction boundaries, authorization checks and ports (traits) for persistence, clock, ID generation, audit and storage.
- **infrastructure:** SQLx repositories, PostgreSQL transaction implementation, file/object storage, password/session adapters and system clock.
- **apps/api:** Axum routes, request/response DTOs, authentication middleware, OpenAPI and error mapping.
- **apps/worker:** scheduled and retryable jobs such as backup, exports, replay orchestration and integrity checks.
- **apps/web:** React interface; it talks only to the API.

Domain code must not know about HTTP status codes, SQL tables, React or deployment configuration.

## 3. Transaction and consistency model

A command that changes business state runs in one PostgreSQL transaction. It validates the aggregate and authorization, locks the necessary rows, writes immutable events/movements and derived records, writes an audit event and an idempotency result, then commits. External side effects (email, file upload, notifications) must not be performed while holding a database transaction. Use an outbox/job record committed with the business transaction.

For stock-changing commands:
1. Lock the relevant inventory balance / product-variant row using a consistent lock order.
2. Re-read available quantity inside the transaction.
3. Allocate FIFO layers.
4. Write the movement and allocations.
5. Update derived balance in the same transaction.
6. Commit only if every invariant holds.

Use database constraints as a second line of defence. Avoid relying on application-level checks alone.

## 4. IDs, ordering and time

- Use UUIDs for externally visible entity and operation IDs.
- Use a database-generated BIGINT ledger sequence for stable total ordering of posted inventory movements.
- Keep `occurred_at` (business/event time), `recorded_at` (system time) and `business_date` (accounting date) distinct.
- Store instants as `TIMESTAMPTZ`; store business dates as `DATE`.
- Store an explicit IANA timezone in application/accounting settings. Never infer a business timezone from the server.
- A deterministic replay ordering must specify the tie-breaker for equal business timestamps: approved business date/time, explicit document sequence, then stable movement ID/sequence according to the finalized replay specification.

## 5. Money and quantity

- No IEEE-754 float for amounts, rates or quantities that affect inventory.
- Money uses a currency-aware value object backed by decimal arithmetic and PostgreSQL `NUMERIC`.
- Quantities use exact decimal/integer representation according to product unit precision. Pack count and pieces-per-pack are distinct.
- Rounding is explicit at defined business boundaries, never implicit in intermediate calculations.
- Persist calculation inputs and rule/version references for posted financial records where reproducibility requires them.

## 6. FIFO model

A receipt produces a cost layer only when accepted into stock. A sale consumes one or more layers in deterministic FIFO order and stores immutable allocation rows linking sale item -> allocation -> cost layer -> source receipt/movement. Returns reference the original sale allocations and restore their original costs. Replays are built as candidate generations, reconciled and atomically activated; prior generations remain available for audit.

UNKNOWN/FREE layers must be explicit cost states, not magic numeric values. Negative stock is rejected in the first release unless a separately specified controlled backorder model is approved.

Detailed policy is in [FIFO_SPECIFICATION.md](FIFO_SPECIFICATION.md).

## 7. Accounting and period controls

Store operational facts independently from their accounting interpretation. Period closure records a snapshot and a durable audit event. A closed period rejects backdated posting or edits unless an explicit privileged reopen/restate workflow is invoked. Reopening never deletes the previous close event or snapshot.

Finance projections are derived from posted financial entries and FIFO allocations. Dashboard values are read models, never the authoritative ledger.

## 8. Security

- Password hashes: Argon2id.
- Browser auth: opaque server-side sessions in Secure, HttpOnly, SameSite cookies; CSRF protection for cookie-authenticated mutations.
- RBAC at application use-case boundaries; API middleware is not the sole authorization layer.
- Secrets only via environment/secret files, never committed.
- Audit actor is a user ID or explicit system/service identity; do not trust a client-supplied actor.
- Validate all input, parameterize SQL, apply request size/time limits and rate limits to authentication.
- Use TLS at the reverse proxy; restrict database networking to the Compose network.

## 9. Backup and recovery

Use PostgreSQL custom-format logical backups initially. Encrypt backups before off-host storage, checksum them, retain a backup manifest and test restores into a disposable database. A successful dump is not proof of recoverability. Document RPO/RTO targets before claiming production readiness.

## 10. Observability

Structured JSON logs with request/correlation IDs; metrics for API latency, DB pool, job queue, FIFO replay and backup outcomes; health and readiness endpoints. Never log passwords, session tokens, full payment credentials or secrets.

## 11. Architectural decisions to validate before production

- Single-owner vs multiple legal entities/warehouses.
- Supported currencies and whether multi-currency is needed.
- Product quantity precision and unit-of-measure model.
- Whether procurement delivery, shipping, partner discounts and fees are allocated to item cost, and by which policy.
- Accounting treatment of buyer-paid vs seller-paid marketplace commission.
- Whether negative stock is always prohibited.
- Business timezone and historical date/tie-break semantics.
- User roles and audit retention.
- Attachment storage and backup retention.
