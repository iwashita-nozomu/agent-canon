#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuthorizeRequest {
    pub customer_id: u64,
    pub amount_cents: u64,
    pub currency: String,
    pub idempotency_key: String,
}

pub fn response_status(result: &Result<String, crate::BillingError>) -> u16 {
    match result {
        Ok(_) => 200,
        Err(error) => error.http_status(),
    }
}

pub fn record_attempt_status() -> u16 {
    204
}
