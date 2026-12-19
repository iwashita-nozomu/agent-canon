use checkout_service::api::CheckoutRequest;
use checkout_service::billing_client::{BillingClient, BillingError};
use checkout_service::{create_checkout, CheckoutResult};

struct StubBilling {
    result: Result<String, BillingError>,
}

impl BillingClient for StubBilling {
    fn authorize(&mut self, _request: &CheckoutRequest) -> Result<String, BillingError> {
        self.result.clone()
    }
}

fn request() -> CheckoutRequest {
    CheckoutRequest {
        customer_id: 7,
        amount_cents: 1250,
        currency: "USD".to_owned(),
    }
}

#[test]
fn authorized_payment_returns_created_payment_id() {
    let mut billing = StubBilling {
        result: Ok("pay-1".to_owned()),
    };

    let result = create_checkout(&mut billing, &request());

    assert_eq!(
        result,
        CheckoutResult::Accepted {
            payment_id: "pay-1".to_owned()
        }
    );
    assert_eq!(result.http_status(), 201);
}

#[test]
fn decline_returns_failure_and_status() {
    let mut billing = StubBilling {
        result: Err(BillingError::Declined),
    };

    let result = create_checkout(&mut billing, &request());

    assert_eq!(
        result,
        CheckoutResult::Failed {
            code: "payment_declined"
        }
    );
    assert_eq!(result.http_status(), 402);
}

#[test]
fn unavailable_billing_returns_failure_and_status() {
    let mut billing = StubBilling {
        result: Err(BillingError::Unavailable),
    };

    let result = create_checkout(&mut billing, &request());

    assert_eq!(
        result,
        CheckoutResult::Failed {
            code: "billing_unavailable"
        }
    );
    assert_eq!(result.http_status(), 500);
}
