pub mod api;
pub mod billing_client;

use api::CheckoutRequest;
use billing_client::{BillingClient, BillingError};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CheckoutResult {
    Accepted { payment_id: String },
    Failed { code: &'static str },
}

impl CheckoutResult {
    pub fn http_status(&self) -> u16 {
        match self {
            Self::Accepted { .. } => 201,
            Self::Failed {
                code: "payment_declined",
            } => 402,
            Self::Failed { .. } => 500,
        }
    }
}

pub fn create_checkout(
    client: &mut dyn BillingClient,
    request: &CheckoutRequest,
) -> CheckoutResult {
    match client.authorize(request) {
        Ok(payment_id) => CheckoutResult::Accepted { payment_id },
        Err(error) => CheckoutResult::Failed {
            code: match error {
                BillingError::Declined => "payment_declined",
                BillingError::Unavailable => "billing_unavailable",
            },
        },
    }
}
