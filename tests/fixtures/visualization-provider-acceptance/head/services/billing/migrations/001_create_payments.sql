CREATE TABLE payments (
    id TEXT PRIMARY KEY,
    customer_id BIGINT NOT NULL,
    amount_cents BIGINT NOT NULL,
    currency TEXT NOT NULL,
    gateway_id TEXT,
    status TEXT NOT NULL
);
