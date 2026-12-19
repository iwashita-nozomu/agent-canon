use checkout_service::api::CheckoutRequest;
use checkout_service::billing_client::{BillingClient, BillingError};
use checkout_service::{create_checkout, CheckoutResult};

struct StubBilling {
    result: Result<String, BillingError>,
    attempts: usize,
}

impl BillingClient for StubBilling {
    fn authorize_with_key(&mut self, _request: &CheckoutRequest) -> Result<String, BillingError> {
        self.result.clone()
    }

    fn record_attempt(&mut self, _request: &CheckoutRequest) {
        self.attempts += 1;
    }
}

fn request() -> CheckoutRequest {
    CheckoutRequest {
        customer_id: 7,
        amount_cents: 1250,
        currency: "USD".to_owned(),
        idempotency_key: "checkout-7-1".to_owned(),
    }
}

#[test]
fn authorized_payment_returns_created_payment_id() {
    let mut billing = StubBilling {
        result: Ok("pay-1".to_owned()),
        attempts: 0,
    };

    let result = create_checkout(&mut billing, &request());

    assert_eq!(
        result,
        CheckoutResult::Accepted {
            payment_id: "pay-1".to_owned()
        }
    );
    assert_eq!(result.http_status(), 201);
    assert_eq!(billing.attempts, 0);
}

#[test]
fn decline_returns_failure_and_status() {
    let mut billing = StubBilling {
        result: Err(BillingError::Declined),
        attempts: 0,
    };

    let result = create_checkout(&mut billing, &request());

    assert_eq!(
        result,
        CheckoutResult::Failed {
            code: "payment_declined"
        }
    );
    assert_eq!(result.http_status(), 402);
    assert_eq!(billing.attempts, 0);
}

#[test]
fn temporary_billing_failure_records_attempt_and_returns_retryable() {
    let mut billing = StubBilling {
        result: Err(BillingError::Unavailable),
        attempts: 0,
    };

    let result = create_checkout(&mut billing, &request());

    assert_eq!(
        result,
        CheckoutResult::Retryable {
            retry_after_seconds: 30
        }
    );
    assert_eq!(result.http_status(), 202);
    assert_eq!(billing.attempts, 1);
}
