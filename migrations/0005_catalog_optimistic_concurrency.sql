ALTER TABLE product_variants
    ADD COLUMN version BIGINT NOT NULL DEFAULT 1;

CREATE INDEX products_status_name_idx ON products(status, name);
CREATE INDEX product_variants_status_name_idx ON product_variants(product_id, status, name);
