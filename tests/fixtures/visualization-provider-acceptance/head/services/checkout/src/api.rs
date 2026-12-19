#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckoutRequest {
    pub customer_id: u64,
    pub amount_cents: u64,
    pub currency: String,
    pub idempotency_key: String,
}
