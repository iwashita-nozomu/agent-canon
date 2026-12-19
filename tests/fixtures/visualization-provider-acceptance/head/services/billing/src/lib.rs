pub mod api;
pub mod gateway;
pub mod store;

use api::AuthorizeRequest;
use gateway::{GatewayResult, PaymentGateway};
use store::PaymentStore;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BillingError {
    Declined,
    Unavailable,
}

impl BillingError {
    pub fn http_status(&self) -> u16 {
        match self {
            Self::Declined => 402,
            Self::Unavailable => 503,
        }
    }
}

pub fn authorize_with_key(
    gateway: &mut dyn PaymentGateway,
    store: &mut dyn PaymentStore,
    request: &AuthorizeRequest,
) -> Result<String, BillingError> {
    match gateway.charge(request)? {
        GatewayResult::Approved { gateway_id } => {
            store.insert_payment(request, &gateway_id);
            Ok(gateway_id)
        }
        GatewayResult::Declined => {
            store.record_decline(request);
            Err(BillingError::Declined)
        }
    }
}

pub fn record_attempt(store: &mut dyn PaymentStore, request: &AuthorizeRequest) {
    store.record_attempt(request);
}
