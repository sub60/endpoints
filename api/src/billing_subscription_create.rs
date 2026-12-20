//! The `POST /billing/{billing_id}/subscription` endpoint.
//!
//! Subscribes a billing profile to a paid plan.

use http::{Method, StatusCode};
use sub60_endpoint::format::{Json, JsonError};
use sub60_endpoint::{PathParams, error};
use sub60_types::{BillingId, PaidPlan, Subscription};

use crate::invoice_pay::ChargeConfirmation;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PathParams)]
#[route("/billing/{billing_id}/subscription")]
pub struct Path {
    pub billing_id: BillingId,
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
    sub60_endpoint::Body,
)]
#[body(Json)]
#[schemars(rename = "CreateSubscriptionRequest")]
pub struct Request {
    pub plan: PaidPlan,
}

#[derive(
    Debug, Clone, PartialEq, Eq, sub60_endpoint::Body, sub60_endpoint::Status,
)]
#[body(Json)]
pub enum Response {
    /// The first period was paid and the subscription is active.
    #[status(StatusCode::CREATED)]
    Created(Subscription),

    /// The first period's charge is waiting for the customer to confirm it.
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
    #[display("the billing profile already has a subscription")]
    #[body(JsonError)]
    #[status(StatusCode::CONFLICT)]
    AlreadySubscribed,
    /// Set the billing profile's email address before subscribing.
    #[display("the billing profile has no email address")]
    #[body(JsonError)]
    #[status(StatusCode::CONFLICT)]
    MissingEmail,
    /// The plan requires a custom agreement.
    #[display("the plan isn't self-serve")]
    #[body(JsonError)]
    #[status(StatusCode::BAD_REQUEST)]
    NotSelfServe,
    /// Overdue invoices must be paid before subscribing again.
    #[display("the billing profile has overdue invoices")]
    #[body(JsonError)]
    #[status(StatusCode::CONFLICT)]
    PastDue,
    /// The charge was declined.
    PaymentFailed(error::DeclinedCharge),
    Internal(error::Internal),
}

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::POST;

    type Head = Path;
    type Body = Request;
    type Response = Result<Response, Error>;
}
