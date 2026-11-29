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

The API is currently a development API. Product catalog endpoints do not yet have authentication or authorization. All host-published ports are therefore bound to loopback. Do not expose these ports publicly or deploy this build as an internet-facing application.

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
- `APP_TIMEZONE`: IANA timezone used by the application, defaults to `Europe/Moscow`.
- `INVENTORY_DOMAIN`: Caddy hostname. Caddy remains loopback-bound in this development compose file.

## Current bootstrap behavior

- PostgreSQL is the authoritative data store.
- SQL migrations run automatically when the API starts.
- No Google Sheets connection is configured.
- No source data is imported.
- No default administrator account is created.
- Authentication, roles enforcement, audit middleware and production deployment hardening are not implemented yet.
