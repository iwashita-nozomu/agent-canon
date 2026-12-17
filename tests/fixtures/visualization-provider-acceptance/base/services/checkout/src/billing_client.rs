use crate::api::CheckoutRequest;

pub const BILLING_AUTHORIZE_URL: &str = "http://billing.local/v1/billing/authorize";

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BillingError {
    Declined,
    Unavailable,
}

pub trait BillingClient {
    fn authorize(&mut self, request: &CheckoutRequest) -> Result<String, BillingError>;
}
