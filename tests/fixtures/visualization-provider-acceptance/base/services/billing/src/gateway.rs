use crate::BillingError;

pub const PAYMENT_GATEWAY_URL: &str = "https://payments.example.test/v1/charges";

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GatewayResult {
    Approved { gateway_id: String },
    Declined,
}

pub trait PaymentGateway {
    fn charge(
        &mut self,
        request: &crate::api::AuthorizeRequest,
    ) -> Result<GatewayResult, BillingError>;
}
