INSERT INTO roles (code, name) VALUES
    ('owner', 'Owner'),
    ('administrator', 'Administrator'),
    ('operator', 'Operator'),
    ('viewer', 'Viewer')
ON CONFLICT (code) DO NOTHING;

CREATE INDEX products_name_idx ON products USING gin (to_tsvector('simple', name));
CREATE INDEX supplies_order_date_idx ON supplies(supplier_order_date DESC);
CREATE INDEX supplies_status_idx ON supplies(status);
CREATE INDEX supply_items_variant_idx ON supply_items(product_variant_id);
CREATE INDEX cost_layers_fifo_idx ON cost_layers(product_variant_id, layer_sequence) WHERE remaining_quantity > 0;
CREATE INDEX fifo_allocations_movement_idx ON fifo_allocations(movement_id);
CREATE INDEX fifo_allocations_layer_idx ON fifo_allocations(cost_layer_id);
CREATE INDEX orders_business_date_idx ON orders(business_date DESC);
CREATE INDEX orders_status_idx ON orders(status);
CREATE INDEX returns_order_idx ON returns(order_id);
CREATE INDEX sessions_user_expiry_idx ON sessions(user_id, expires_at) WHERE revoked_at IS NULL;
CREATE INDEX outbox_jobs_lease_idx ON outbox_jobs(lease_until) WHERE status = 'leased';
