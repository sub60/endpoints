//! The `PATCH /billing/{billing_id}/subscription` endpoint.
//!
//! Changes a [`Subscription`] and returns the updated version.

use http::{Method, StatusCode};
use sub60_endpoint::error;
use sub60_endpoint::format::{Json, JsonError};
use sub60_types::{PaidPlan, Subscription};

use crate::invoice_pay::ChargeConfirmation;

pub type Path = crate::billing_subscription_create::Path;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    sub60_endpoint::Body,
)]
#[body(Json)]
#[serde(deny_unknown_fields)]
#[schemars(rename = "UpdateSubscriptionRequest")]
pub struct Request {
    /// Omit this field to keep the current plan and any pending change.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<PlanChange>,
    /// The maximum number of bytes all accounts on the profile can store
    /// beyond the plan's included storage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_overage_bytes: Option<u64>,
}

#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum PlanChange {
    /// End the subscription after the current period, replacing any pending
    /// downgrade.
    CancelAtPeriodEnd,
    /// Choosing the current plan undoes a pending downgrade or cancellation.
    #[serde(untagged)]
    SwitchTo(PaidPlan),
}

#[derive(
    Debug, Clone, PartialEq, Eq, sub60_endpoint::Body, sub60_endpoint::Status,
)]
#[body(Json)]
pub enum Response {
    #[status(StatusCode::OK)]
    Updated(Subscription),
    /// An upgrade's charge is waiting for the customer to confirm it.
    #[status(StatusCode::ACCEPTED)]
    ConfirmationRequired(ChargeConfirmation),
}

#[derive(
    Debug,
    derive_more::Display,
    derive_more::From,
    sub60_endpoint::Body,
    sub60_endpoint::Status,
)]
pub enum Error {
    Unauthorized(error::Unauthorized),
    Forbidden(error::Forbidden),
    NotFound(error::NotFound),
    #[display(
        "max_overage_bytes can't be set on a subscription without storage \
         overage"
    )]
    #[body(JsonError)]
    #[status(StatusCode::BAD_REQUEST)]
    NoStorageOverage,
    /// The billing profile is on its base plan.
    #[display("the billing profile has no subscription")]
    #[body(JsonError)]
    #[status(StatusCode::CONFLICT)]
    NoSubscription,
    /// The plan requires a custom agreement.
    #[display("the plan isn't self-serve")]
    #[body(JsonError)]
    #[status(StatusCode::BAD_REQUEST)]
    NotSelfServe,
    /// `max_overage_bytes` is larger than [`i64::MAX`].
    #[display("max_overage_bytes is larger than 2^63 - 1")]
    #[body(JsonError)]
    #[status(StatusCode::BAD_REQUEST)]
    OverageTooLarge,
    /// Overdue invoices must be paid before the plan can change.
    #[display("the billing profile has overdue invoices")]
    #[body(JsonError)]
    #[status(StatusCode::CONFLICT)]
    PastDue,
    /// The charge was declined.
    PaymentFailed(error::DeclinedCharge),
    Internal(error::Internal),
}

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::PATCH;

    type Head = Path;
    type Body = Request;
    type Response = Result<Response, Error>;
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{PaidPlan, PlanChange, Request};

    #[test]
    fn plan_changes_round_trip_independently_of_the_overage_limit() {
        for (json, plan) in [
            (
                json!({ "plan": "cancel_at_period_end" }),
                Some(PlanChange::CancelAtPeriodEnd),
            ),
            (
                json!({ "plan": "pro", "max_overage_bytes": 0 }),
                Some(PlanChange::SwitchTo(PaidPlan::Pro)),
            ),
            (json!({ "max_overage_bytes": 0 }), None),
        ] {
            let request: Request =
                serde_json::from_value(json.clone()).unwrap();
            assert_eq!(request.plan, plan);
            assert_eq!(serde_json::to_value(request).unwrap(), json);
        }
    }

    #[test]
    fn conflicting_plan_changes_are_rejected() {
        for json in [
            r#"{"plan":"pro","plan":"cancel_at_period_end"}"#,
            r#"{"plan":"pro","cancel_at_period_end":true}"#,
        ] {
            assert!(serde_json::from_str::<Request>(json).is_err());
        }
    }
}
