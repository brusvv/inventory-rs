-- Initial operational schema. This migration intentionally contains no imported user data.
CREATE EXTENSION IF NOT EXISTS pgcrypto;

CREATE TABLE app_settings (
    key TEXT PRIMARY KEY,
    value JSONB NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email TEXT NOT NULL UNIQUE,
    display_name TEXT NOT NULL,
    password_hash TEXT NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('active', 'disabled')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE roles (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    code TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL
);

CREATE TABLE user_roles (
    user_id UUID NOT NULL REFERENCES users(id),
    role_id UUID NOT NULL REFERENCES roles(id),
    PRIMARY KEY (user_id, role_id)
);

CREATE TABLE sessions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id),
    token_hash TEXT NOT NULL UNIQUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    expires_at TIMESTAMPTZ NOT NULL,
    revoked_at TIMESTAMPTZ,
    last_seen_at TIMESTAMPTZ
);

CREATE TABLE products (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    sku TEXT UNIQUE,
    name TEXT NOT NULL,
    brand TEXT,
    description TEXT,
    status TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'archived')),
    version BIGINT NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE product_variants (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    product_id UUID NOT NULL REFERENCES products(id),
    variant_code TEXT NOT NULL,
    name TEXT NOT NULL,
    attributes JSONB NOT NULL DEFAULT '{}'::jsonb,
    unit_of_measure TEXT NOT NULL DEFAULT 'piece',
    quantity_scale SMALLINT NOT NULL DEFAULT 0 CHECK (quantity_scale BETWEEN 0 AND 6),
    pieces_per_pack NUMERIC(18,6),
    status TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'archived')),
    UNIQUE (product_id, variant_code)
);

CREATE TABLE suppliers (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name TEXT NOT NULL,
    external_reference TEXT,
    notes TEXT,
    status TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'archived'))
);

CREATE TABLE supplies (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    supply_number TEXT NOT NULL UNIQUE,
    supplier_id UUID REFERENCES suppliers(id),
    supplier_order_date DATE NOT NULL,
    expected_delivery_date DATE,
    status TEXT NOT NULL CHECK (status IN ('draft', 'ordered', 'dispatched', 'awaiting_receipt', 'partially_received', 'received', 'cancelled')),
    currency CHAR(3) NOT NULL,
    goods_amount NUMERIC(24,8) NOT NULL DEFAULT 0 CHECK (goods_amount >= 0),
    shipping_amount NUMERIC(24,8) NOT NULL DEFAULT 0 CHECK (shipping_amount >= 0),
    partner_discount_amount NUMERIC(24,8) NOT NULL DEFAULT 0 CHECK (partner_discount_amount >= 0),
    notes TEXT,
    created_by UUID REFERENCES users(id),
    version BIGINT NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE supply_items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    supply_id UUID NOT NULL REFERENCES supplies(id),
    product_variant_id UUID NOT NULL REFERENCES product_variants(id),
    ordered_quantity NUMERIC(18,6) NOT NULL CHECK (ordered_quantity > 0),
    received_quantity NUMERIC(18,6) NOT NULL DEFAULT 0 CHECK (received_quantity >= 0),
    unit_cost NUMERIC(24,8) NOT NULL CHECK (unit_cost >= 0),
    line_discount NUMERIC(24,8) NOT NULL DEFAULT 0 CHECK (line_discount >= 0),
    currency CHAR(3) NOT NULL,
    status TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'partially_received', 'received', 'cancelled'))
);

CREATE TABLE supply_shipments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    supply_id UUID NOT NULL REFERENCES supplies(id),
    carrier TEXT,
    tracking_reference TEXT,
    dispatched_at TIMESTAMPTZ,
    expected_at TIMESTAMPTZ,
    received_at TIMESTAMPTZ,
    status TEXT NOT NULL DEFAULT 'planned' CHECK (status IN ('planned', 'dispatched', 'in_transit', 'received', 'cancelled'))
);

CREATE TABLE supply_shipment_items (
    shipment_id UUID NOT NULL REFERENCES supply_shipments(id),
    supply_item_id UUID NOT NULL REFERENCES supply_items(id),
    quantity NUMERIC(18,6) NOT NULL CHECK (quantity > 0),
    PRIMARY KEY (shipment_id, supply_item_id)
);

CREATE TABLE inventory_movements (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    ledger_sequence BIGINT GENERATED ALWAYS AS IDENTITY UNIQUE,
    product_variant_id UUID NOT NULL REFERENCES product_variants(id),
    movement_type TEXT NOT NULL CHECK (movement_type IN ('receipt', 'sale', 'return', 'manual_increase', 'manual_decrease', 'correction_in', 'correction_out')),
    quantity_delta NUMERIC(18,6) NOT NULL CHECK (quantity_delta <> 0),
    occurred_at TIMESTAMPTZ NOT NULL,
    business_date DATE NOT NULL,
    recorded_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    source_type TEXT NOT NULL,
    source_id UUID NOT NULL,
    actor_id UUID REFERENCES users(id),
    reversal_of_movement_id UUID REFERENCES inventory_movements(id),
    UNIQUE (source_type, source_id, movement_type)
);

CREATE INDEX inventory_movements_variant_sequence_idx ON inventory_movements(product_variant_id, ledger_sequence);
CREATE INDEX inventory_movements_variant_business_date_idx ON inventory_movements(product_variant_id, business_date, occurred_at);

CREATE TABLE inventory_balances (
    product_variant_id UUID PRIMARY KEY REFERENCES product_variants(id),
    on_hand_quantity NUMERIC(18,6) NOT NULL DEFAULT 0,
    reserved_quantity NUMERIC(18,6) NOT NULL DEFAULT 0,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    version BIGINT NOT NULL DEFAULT 1,
    CHECK (on_hand_quantity >= 0),
    CHECK (reserved_quantity >= 0),
    CHECK (reserved_quantity <= on_hand_quantity)
);

CREATE TABLE fifo_generations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    generation_number BIGINT NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('candidate', 'validated', 'active', 'failed', 'superseded')),
    input_watermark BIGINT NOT NULL,
    policy_version TEXT NOT NULL,
    validation_report JSONB,
    started_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    completed_at TIMESTAMPTZ,
    activated_at TIMESTAMPTZ,
    UNIQUE (generation_number)
);

CREATE UNIQUE INDEX fifo_one_active_generation_idx ON fifo_generations ((status)) WHERE status = 'active';

CREATE TABLE cost_layers (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    product_variant_id UUID NOT NULL REFERENCES product_variants(id),
    source_movement_id UUID NOT NULL REFERENCES inventory_movements(id),
    received_quantity NUMERIC(18,6) NOT NULL CHECK (received_quantity > 0),
    remaining_quantity NUMERIC(18,6) NOT NULL CHECK (remaining_quantity >= 0),
    unit_cost NUMERIC(24,8) NOT NULL CHECK (unit_cost >= 0),
    currency CHAR(3) NOT NULL,
    cost_status TEXT NOT NULL CHECK (cost_status IN ('known', 'unknown', 'free')),
    layer_sequence BIGINT GENERATED ALWAYS AS IDENTITY UNIQUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK (remaining_quantity <= received_quantity),
    CHECK (cost_status <> 'unknown' OR unit_cost = 0),
    CHECK (cost_status <> 'free' OR unit_cost = 0)
);

CREATE TABLE fifo_allocations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    generation_id UUID NOT NULL REFERENCES fifo_generations(id),
    movement_id UUID NOT NULL REFERENCES inventory_movements(id),
    cost_layer_id UUID NOT NULL REFERENCES cost_layers(id),
    order_item_id UUID,
    quantity NUMERIC(18,6) NOT NULL CHECK (quantity > 0),
    unit_cost NUMERIC(24,8) NOT NULL CHECK (unit_cost >= 0),
    allocated_cost NUMERIC(24,8) NOT NULL CHECK (allocated_cost >= 0),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE orders (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    order_number TEXT NOT NULL UNIQUE,
    business_date DATE NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('draft', 'confirmed', 'dispatched', 'completed', 'cancelled', 'returned')),
    currency CHAR(3) NOT NULL,
    goods_amount NUMERIC(24,8) NOT NULL DEFAULT 0,
    discount_amount NUMERIC(24,8) NOT NULL DEFAULT 0,
    commission_amount NUMERIC(24,8) NOT NULL DEFAULT 0,
    commission_payer TEXT NOT NULL CHECK (commission_payer IN ('buyer', 'seller')),
    payable_total NUMERIC(24,8) NOT NULL DEFAULT 0,
    seller_revenue NUMERIC(24,8) NOT NULL DEFAULT 0,
    cogs_total NUMERIC(24,8) NOT NULL DEFAULT 0,
    profit_total NUMERIC(24,8) NOT NULL DEFAULT 0,
    created_by UUID REFERENCES users(id),
    version BIGINT NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE order_items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    order_id UUID NOT NULL REFERENCES orders(id),
    product_variant_id UUID NOT NULL REFERENCES product_variants(id),
    quantity NUMERIC(18,6) NOT NULL CHECK (quantity > 0),
    unit_price NUMERIC(24,8) NOT NULL CHECK (unit_price >= 0),
    line_discount NUMERIC(24,8) NOT NULL DEFAULT 0 CHECK (line_discount >= 0),
    line_total NUMERIC(24,8) NOT NULL DEFAULT 0,
    cogs_total NUMERIC(24,8) NOT NULL DEFAULT 0
);

CREATE TABLE shipments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    order_id UUID NOT NULL REFERENCES orders(id),
    carrier TEXT,
    tracking_reference TEXT,
    dispatched_at TIMESTAMPTZ,
    delivered_at TIMESTAMPTZ,
    status TEXT NOT NULL CHECK (status IN ('prepared', 'dispatched', 'in_transit', 'delivered', 'lost', 'cancelled'))
);

CREATE TABLE shipment_items (
    shipment_id UUID NOT NULL REFERENCES shipments(id),
    order_item_id UUID NOT NULL REFERENCES order_items(id),
    quantity NUMERIC(18,6) NOT NULL CHECK (quantity > 0),
    PRIMARY KEY (shipment_id, order_item_id)
);

CREATE TABLE returns (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    order_id UUID NOT NULL REFERENCES orders(id),
    returned_at TIMESTAMPTZ NOT NULL,
    business_date DATE NOT NULL,
    reason TEXT,
    status TEXT NOT NULL CHECK (status IN ('draft', 'posted', 'cancelled')),
    created_by UUID REFERENCES users(id)
);

CREATE TABLE return_items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    return_id UUID NOT NULL REFERENCES returns(id),
    order_item_id UUID NOT NULL REFERENCES order_items(id),
    original_allocation_id UUID NOT NULL REFERENCES fifo_allocations(id),
    quantity NUMERIC(18,6) NOT NULL CHECK (quantity > 0),
    restored_cost NUMERIC(24,8) NOT NULL CHECK (restored_cost >= 0)
);

CREATE TABLE accounting_periods (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    starts_on DATE NOT NULL,
    ends_on DATE NOT NULL,
    timezone TEXT NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('open', 'closed')),
    closed_at TIMESTAMPTZ,
    closed_by UUID REFERENCES users(id),
    version BIGINT NOT NULL DEFAULT 1,
    CHECK (ends_on >= starts_on)
);

CREATE TABLE period_snapshots (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    period_id UUID NOT NULL REFERENCES accounting_periods(id),
    snapshot_version BIGINT NOT NULL,
    totals JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    created_by UUID REFERENCES users(id),
    UNIQUE (period_id, snapshot_version)
);

CREATE TABLE audit_events (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    actor_user_id UUID REFERENCES users(id),
    actor_type TEXT NOT NULL CHECK (actor_type IN ('user', 'system', 'worker')),
    action TEXT NOT NULL,
    entity_type TEXT NOT NULL,
    entity_id UUID NOT NULL,
    occurred_at TIMESTAMPTZ NOT NULL,
    recorded_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    correlation_id UUID,
    reason TEXT,
    details JSONB NOT NULL DEFAULT '{}'::jsonb
);

CREATE INDEX audit_events_entity_idx ON audit_events(entity_type, entity_id, recorded_at);

CREATE TABLE idempotency_records (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    scope TEXT NOT NULL,
    idempotency_key TEXT NOT NULL,
    request_hash TEXT NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('in_progress', 'completed', 'failed')),
    response_status INTEGER,
    response_body JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    completed_at TIMESTAMPTZ,
    UNIQUE (scope, idempotency_key)
);

CREATE TABLE outbox_jobs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    job_type TEXT NOT NULL,
    payload JSONB NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'leased', 'completed', 'failed', 'dead')),
    attempts INTEGER NOT NULL DEFAULT 0,
    available_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    lease_until TIMESTAMPTZ,
    last_error TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX outbox_jobs_poll_idx ON outbox_jobs(status, available_at);

CREATE TABLE backup_records (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    backup_format TEXT NOT NULL,
    storage_key TEXT NOT NULL,
    checksum_sha256 TEXT NOT NULL,
    size_bytes BIGINT NOT NULL CHECK (size_bytes >= 0),
    database_version TEXT NOT NULL,
    verification_status TEXT NOT NULL CHECK (verification_status IN ('pending', 'verified', 'failed')),
    restore_tested_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
