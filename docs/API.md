# API v1 — initial catalog contract

Base path: `/api/v1`

The API uses bearer sessions. Except for health and login, all current business endpoints require an active authenticated user. Role-based permissions are not enforced yet. Keep the development stack loopback-bound until the authorization model and security controls are complete.

## Health

- `GET /health` — process health.
- `GET /ready` — PostgreSQL connectivity.

## Authentication

### Bootstrap the first owner

Set `BOOTSTRAP_ADMIN_EMAIL` and `BOOTSTRAP_ADMIN_PASSWORD` before the first API startup. If the users table is empty, the API creates the owner account and assigns the `owner` role. The password must contain at least 12 characters.

Bootstrap does nothing after the first user exists. Remove the bootstrap credentials from the environment after initial setup.

### Login

`POST /api/v1/auth/login`

Request:

```json
{
  "email": "admin@example.test",
  "password": "replace-with-your-password"
}
```

Returns a random bearer access token and basic user details. The token is shown once and must be treated as a secret.

### Logout

`POST /api/v1/auth/logout`

Requires `Authorization: Bearer <access_token>`. Revokes the current session.

### Authenticated requests

Send:

```http
Authorization: Bearer <access_token>
```

Sessions expire after 30 days. The database stores only a SHA-256 hash of the token. Passwords are hashed with Argon2. The current browser UI keeps the token in memory and requires a new login after refresh.

## Products

### List products

`GET /api/v1/products?limit=50&offset=0`

- Requires authentication.
- Default limit: 50.
- Maximum limit: 100.
- Negative offsets are normalized to zero.
- Only active products are returned.

### Create product

`POST /api/v1/products`

Requires authentication.

Request:

```json
{
  "sku": "Jade-Air",
  "name": "X-Raypad Jade Air",
  "brand": "X-Raypad",
  "description": "Optional description"
}
```

- `name` is required and cannot be blank.
- Blank optional strings are stored as NULL.
- SKU must be unique when provided.

## Product variants

### List variants

`GET /api/v1/products/{product_id}/variants`

Requires authentication. Returns active variants for the product.

### Create variant

`POST /api/v1/products/{product_id}/variants`

Requires authentication.

Request:

```json
{
  "variant_code": "6.5-MM",
  "name": "6,5 мм",
  "diameter_mm": "6.5",
  "thickness_mm": "0.85",
  "shape": "Balanced Flat",
  "material": "PTFE",
  "foam_present": true,
  "pieces_per_pack": "40"
}
```

- `variant_code` and `name` are required.
- Diameter and thickness must be positive when specified.
- Pieces per pack must be a positive whole number when specified.
- Diameter, thickness and pack contents use decimal strings to avoid binary floating-point input.
- `foam_present` is tri-state: true, false or null (not specified).

## Error responses

JSON shape:

```json
{ "error": "description" }
```

- 401 — missing, expired, revoked or invalid bearer token.
- 404 — referenced product does not exist.
- 409 — duplicate SKU or variant code.
- 422 — invalid domain input.
- 500 — internal error; details are not exposed to the client.

## Current limitations

- Role-based permission enforcement and user management are not implemented.
- Login rate limiting and password reset are not implemented.
- No update/archive endpoints yet.
- No cursor pagination.
- No OpenAPI document yet.
- No idempotency key handling yet.
