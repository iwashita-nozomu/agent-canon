use crate::api::AuthorizeRequest;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PaymentRecord {
    pub customer_id: u64,
    pub amount_cents: u64,
    pub currency: String,
    pub gateway_id: String,
    pub idempotency_key: String,
    pub attempt_count: u32,
    pub status: &'static str,
}

pub trait PaymentStore {
    fn insert_payment(&mut self, request: &AuthorizeRequest, gateway_id: &str);

    fn record_decline(&mut self, request: &AuthorizeRequest);

    fn record_attempt(&mut self, request: &AuthorizeRequest);
}
