use billing_service::api::AuthorizeRequest;
use billing_service::gateway::{GatewayResult, PaymentGateway};
use billing_service::store::{PaymentRecord, PaymentStore};
use billing_service::{authorize_with_key, record_attempt, BillingError};

struct StubGateway(Result<GatewayResult, BillingError>);

impl PaymentGateway for StubGateway {
    fn charge(&mut self, _request: &AuthorizeRequest) -> Result<GatewayResult, BillingError> {
        self.0.clone()
    }
}

#[derive(Default)]
struct MemoryStore {
    payments: Vec<PaymentRecord>,
    declines: usize,
    attempts: usize,
}

impl PaymentStore for MemoryStore {
    fn insert_payment(&mut self, request: &AuthorizeRequest, gateway_id: &str) {
        self.payments.push(PaymentRecord {
            customer_id: request.customer_id,
            amount_cents: request.amount_cents,
            currency: request.currency.clone(),
            gateway_id: gateway_id.to_owned(),
            idempotency_key: request.idempotency_key.clone(),
            attempt_count: 0,
            status: "authorized",
        });
    }

    fn record_attempt(&mut self, _request: &AuthorizeRequest) {
        self.attempts += 1;
    }

    fn record_decline(&mut self, _request: &AuthorizeRequest) {
        self.declines += 1;
    }
}

fn request() -> AuthorizeRequest {
    AuthorizeRequest {
        customer_id: 7,
        amount_cents: 1250,
        currency: "USD".to_owned(),
        idempotency_key: "checkout-7-1".to_owned(),
    }
}

#[test]
fn approval_persists_payment() {
    let mut gateway = StubGateway(Ok(GatewayResult::Approved {
        gateway_id: "gw-1".to_owned(),
    }));
    let mut store = MemoryStore::default();

    let result = authorize_with_key(&mut gateway, &mut store, &request());

    assert_eq!(result, Ok("gw-1".to_owned()));
    assert_eq!(billing_service::api::response_status(&result), 200);
    assert_eq!(store.payments.len(), 1);
    assert_eq!(store.payments[0].status, "authorized");
    assert_eq!(store.attempts, 0);
}

#[test]
fn decline_is_recorded_without_payment() {
    let mut gateway = StubGateway(Ok(GatewayResult::Declined));
    let mut store = MemoryStore::default();

    let result = authorize_with_key(&mut gateway, &mut store, &request());

    assert_eq!(result, Err(BillingError::Declined));
    assert_eq!(billing_service::api::response_status(&result), 402);
    assert!(store.payments.is_empty());
    assert_eq!(store.attempts, 0);
    assert_eq!(store.declines, 1);
}

#[test]
fn unavailable_gateway_returns_error_without_recording_attempt() {
    let mut gateway = StubGateway(Err(BillingError::Unavailable));
    let mut store = MemoryStore::default();

    let result = authorize_with_key(&mut gateway, &mut store, &request());

    assert_eq!(result, Err(BillingError::Unavailable));
    assert_eq!(billing_service::api::response_status(&result), 503);
    assert!(store.payments.is_empty());
    assert_eq!(store.attempts, 0);
}

#[test]
fn record_attempt_endpoint_persists_retryable_attempt() {
    let mut store = MemoryStore::default();

    record_attempt(&mut store, &request());

    assert_eq!(store.attempts, 1);
    assert!(store.payments.is_empty());
}

#[test]
fn record_attempt_endpoint_returns_no_content() {
    assert_eq!(billing_service::api::record_attempt_status(), 204);
}
