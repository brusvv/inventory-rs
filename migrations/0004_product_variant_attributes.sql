ALTER TABLE product_variants
    ADD COLUMN diameter_mm NUMERIC(10,3),
    ADD COLUMN thickness_mm NUMERIC(10,3),
    ADD COLUMN shape TEXT,
    ADD COLUMN material TEXT,
    ADD COLUMN foam_present BOOLEAN;

ALTER TABLE product_variants
    ADD CONSTRAINT product_variants_diameter_positive
        CHECK (diameter_mm IS NULL OR diameter_mm > 0),
    ADD CONSTRAINT product_variants_thickness_positive
        CHECK (thickness_mm IS NULL OR thickness_mm > 0),
    ADD CONSTRAINT product_variants_pack_size_positive
        CHECK (pieces_per_pack IS NULL OR (pieces_per_pack > 0 AND pieces_per_pack = trunc(pieces_per_pack)));

CREATE INDEX product_variants_product_idx ON product_variants(product_id);
CREATE INDEX product_variants_attributes_idx ON product_variants USING gin(attributes);
