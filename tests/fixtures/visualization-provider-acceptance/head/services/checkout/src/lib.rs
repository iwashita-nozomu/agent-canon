pub mod api;
pub mod billing_client;

use api::CheckoutRequest;
use billing_client::{BillingClient, BillingError};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CheckoutResult {
    Accepted { payment_id: String },
    Failed { code: &'static str },
    Retryable { retry_after_seconds: u64 },
}

impl CheckoutResult {
    pub fn http_status(&self) -> u16 {
        match self {
            Self::Accepted { .. } => 201,
            Self::Failed {
                code: "payment_declined",
            } => 402,
            Self::Failed { .. } => 500,
            Self::Retryable { .. } => 202,
        }
    }
}

pub fn create_checkout(
    client: &mut dyn BillingClient,
    request: &CheckoutRequest,
) -> CheckoutResult {
    match client.authorize_with_key(request) {
        Ok(payment_id) => CheckoutResult::Accepted { payment_id },
        Err(BillingError::Declined) => CheckoutResult::Failed {
            code: "payment_declined",
        },
        Err(BillingError::Unavailable) => {
            client.record_attempt(request);
            CheckoutResult::Retryable {
                retry_after_seconds: 30,
            }
        }
    }
}
