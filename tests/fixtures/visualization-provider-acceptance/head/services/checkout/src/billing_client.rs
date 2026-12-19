use crate::api::CheckoutRequest;

pub const BILLING_AUTHORIZE_URL: &str = "http://billing.local/v2/billing/authorize";
pub const BILLING_ATTEMPT_URL: &str = "http://billing.local/v1/billing/attempts";

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BillingError {
    Declined,
    Unavailable,
}

pub trait BillingClient {
    fn authorize_with_key(&mut self, request: &CheckoutRequest) -> Result<String, BillingError>;

    fn record_attempt(&mut self, request: &CheckoutRequest);
}
