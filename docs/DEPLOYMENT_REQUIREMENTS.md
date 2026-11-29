# Deployment and Resource Requirements

This document gives preliminary sizing guidance for a **single-VPS Docker Compose deployment** of Inventory RS.

> These are planning estimates, not benchmark results or guaranteed limits. The current repository is an early MVP; the complete business workflows, reporting, backup jobs and production workload have not yet been implemented or load-tested.

## Recommended starting sizes

| Profile | CPU | RAM | SSD/NVMe | Use case |
|---|---:|---:|---:|---|
| Minimum | 2 vCPU | 4 GB | 40 GB | Trial, one/few users, light traffic and a small catalogue |
| Recommended | 4 vCPU | 8 GB | 80 GB | Normal daily use, several concurrent users, background jobs and moderate history |
| Growth headroom | 8 vCPU | 16 GB | 160 GB+ | More concurrency, large history, heavier reports, imports or FIFO replay |

For a real deployment, start with **4 vCPU / 8 GB RAM / 80 GB NVMe** unless the workload is known to be very small. The 2/4/40 profile is a low-load starting point, not the target for every future feature.

## What is included in the estimate

The single host runs:

- PostgreSQL 17 — primary business database and indexes.
- Rust API — HTTP requests, validation and transactional use cases.
- Rust worker — background tasks such as imports, reports, replay and backup orchestration as these are implemented.
- React web application served by Nginx.
- Caddy — reverse proxy and, in a production configuration, TLS termination.
- Docker Engine, operating system and monitoring/maintenance overhead.

The current worker is only a placeholder and the full workload is not implemented. Resource use will change as features are added.

## Storage planning

The disk estimate must cover more than the database's current size:

- PostgreSQL data, indexes, WAL and temporary files.
- Docker images and container logs.
- Application logs and generated exports.
- Temporary space for imports, database maintenance and restore tests.
- Operating-system updates and free-space safety margin.

Keep verified backups on a separate VPS, object storage or another independent destination. A backup stored only on the same disk does not protect against disk or host failure. If backup retention is long or files/attachments are introduced, size backup storage separately.

The 40/80/160 GB values are starting allocations, not data caps. Review actual database growth and backup sizes regularly, and expand storage before the filesystem becomes nearly full.

## Deployment assumptions and limitations

- One VPS and one PostgreSQL instance; no high availability or database replica.
- No separate object-storage service is assumed.
- No large media library is assumed.
- The recommendations assume ordinary inventory and finance traffic, not high-volume public SaaS traffic.
- Production readiness still requires authorization enforcement, rate limiting, TLS/security review, monitoring, off-host backups and a successful restore drill.
- Do not expose the current early-MVP Compose ports publicly.

## How to size after launch

1. Begin with the recommended profile when the application becomes operational.
2. Monitor CPU saturation, memory pressure, disk space, PostgreSQL database/WAL growth and request/job latency.
3. Investigate slow queries and indexes before assuming that adding CPU or RAM is the only solution.
4. Increase RAM/CPU when sustained concurrency or report/replay workloads require it.
5. Increase disk or move backups to independent storage before free space becomes critical.
6. Run a representative load test and a restore test before treating any sizing as validated.

These values should be revised after realistic data volumes, concurrent-user counts and background-job schedules are known.
