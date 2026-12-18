//! The `POST /accounts/{account_id}/billing/subscription` endpoint.
//!
//! Subscribes an account to a paid plan.

use http::{Method, StatusCode};
use sub60_endpoint::error;
use sub60_endpoint::format::{Json, JsonError};
use sub60_types::PaidPlan;

use crate::account_billing_subscription_get::Subscription;
use crate::invoice_pay::ChargeConfirmation;

pub type Path = crate::account_billing_subscription_get::Path;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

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
    /// The account was subscribed and the first period was paid.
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
    #[display("the account already has a subscription")]
    #[body(JsonError)]
    #[status(StatusCode::CONFLICT)]
    AlreadySubscribed,
    /// The plan is set by hand, and accounts can't switch to it themselves.
    #[display("the plan isn't self-serve")]
    #[body(JsonError)]
    #[status(StatusCode::BAD_REQUEST)]
    NotSelfServe,
    /// The account has overdue invoices that have to be paid before it can
    /// subscribe again.
    #[display("the account has overdue invoices")]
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
