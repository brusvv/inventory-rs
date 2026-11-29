-- FIFO generations are scoped to a product variant in the first release.
ALTER TABLE fifo_generations
    ADD COLUMN product_variant_id UUID REFERENCES product_variants(id);

DROP INDEX fifo_one_active_generation_idx;

CREATE UNIQUE INDEX fifo_one_active_generation_per_variant_idx
    ON fifo_generations(product_variant_id)
    WHERE status = 'active';

CREATE INDEX fifo_generation_variant_number_idx
    ON fifo_generations(product_variant_id, generation_number DESC);
