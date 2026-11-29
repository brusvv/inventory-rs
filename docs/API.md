# API v1 — initial catalog contract

Base path: `/api/v1`

This is an early development API. It is not authenticated and must remain bound to loopback until authentication, authorization, rate limiting and audit middleware are implemented.

## Health

- `GET /health` — process health.
- `GET /ready` — PostgreSQL connectivity.

## Products

### List products

`GET /api/v1/products?limit=50&offset=0`

- Default limit: 50.
- Maximum limit: 100.
- Negative offsets are normalized to zero.
- Only active products are returned.

### Create product

`POST /api/v1/products`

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

Returns active variants for the product.

### Create variant

`POST /api/v1/products/{product_id}/variants`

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

- 404 — referenced product does not exist.
- 409 — duplicate SKU or variant code.
- 422 — invalid domain input.
- 500 — internal error; details are not exposed to the client.

## Current limitations

- No authentication or authorization.
- No update/archive endpoints yet.
- No cursor pagination.
- No OpenAPI document yet.
- No idempotency key handling yet.
- No rate limiting.
