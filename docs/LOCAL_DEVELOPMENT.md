# Local development

## Requirements

- Docker Engine with the Compose plugin.
- Git.

## Start the stack

From the repository root:

```bash
cp .env.example .env
docker compose --env-file .env -f deploy/docker-compose.yml up --build -d
docker compose --env-file .env -f deploy/docker-compose.yml ps
```

The API applies pending SQLx migrations at startup. The web app is available at:

- Web: http://127.0.0.1:8081
- API health: http://127.0.0.1:8080/health
- API readiness: http://127.0.0.1:8080/ready
- Caddy: http://127.0.0.1:8082

The API currently uses bearer sessions and creates the first owner once when both bootstrap environment variables are configured and the users table is empty. All host-published ports remain bound to loopback. Do not expose this build publicly until authorization policy, rate limiting, HTTPS deployment and security review are complete.

## Stop

```bash
docker compose --env-file .env -f deploy/docker-compose.yml down
```

To also remove the local database volume (destructive; deletes all local data):

```bash
docker compose --env-file .env -f deploy/docker-compose.yml down -v
```

## Environment

- `POSTGRES_PASSWORD`: local database password; change it from the example.
- `BOOTSTRAP_ADMIN_EMAIL` and `BOOTSTRAP_ADMIN_PASSWORD`: first owner credentials. Change both before first start; the password must contain at least 12 characters.
- `APP_TIMEZONE`: IANA timezone used by the application, defaults to `Europe/Moscow`.
- `INVENTORY_DOMAIN`: Caddy hostname. Caddy remains loopback-bound in this development compose file.

## Current bootstrap behavior

- PostgreSQL is the authoritative data store.
- SQL migrations run automatically when the API starts.
- No Google Sheets connection is configured.
- No source data is imported.
- The first owner is created only when the bootstrap email and password are configured and the users table is empty. Remove bootstrap credentials from `.env` after the first successful start.
- Passwords are hashed with Argon2. Session tokens are random bearer secrets; only SHA-256 token hashes are stored in PostgreSQL.
- Sessions expire after 30 days and can be revoked by logging out.
- The browser keeps the bearer token in memory only; refreshing the page requires signing in again.
- Role records exist, but role-based permission enforcement, user management and login rate limiting are not implemented yet.
- Authentication, roles enforcement, audit middleware and production deployment hardening are not implemented yet.
