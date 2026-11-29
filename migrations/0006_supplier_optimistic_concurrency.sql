ALTER TABLE suppliers
    ADD COLUMN version BIGINT NOT NULL DEFAULT 1,
    ADD COLUMN updated_at TIMESTAMPTZ NOT NULL DEFAULT now();

CREATE INDEX suppliers_active_name_idx
    ON suppliers (name, id)
    WHERE status = 'active';
