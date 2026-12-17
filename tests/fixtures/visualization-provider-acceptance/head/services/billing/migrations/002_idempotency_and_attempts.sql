ALTER TABLE payments ADD COLUMN idempotency_key TEXT;
ALTER TABLE payments ADD COLUMN attempt_count INTEGER NOT NULL DEFAULT 0;

CREATE UNIQUE INDEX payments_idempotency_key_unique
    ON payments (idempotency_key)
    WHERE idempotency_key IS NOT NULL;
