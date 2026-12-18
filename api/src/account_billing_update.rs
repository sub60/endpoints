//! The `PATCH /accounts/{account_id}/billing` endpoint.
//!
//! Changes an account's billing details, and returns the updated [`Billing`].

use http::{Method, StatusCode};
use sub60_endpoint::error;
use sub60_endpoint::format::Json;
use sub60_types::{Billing, EmailAddress, PaymentMethodId};

use crate::account_billing_get;

pub type Path = account_billing_get::Path;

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
#[schemars(rename = "UpdateBillingRequest")]
pub struct Request {
    /// The new email address billing notices are sent to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub billing_email: Option<EmailAddress>,
    /// The ID of the payment method to make the default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_payment_method_id: Option<PaymentMethodId>,
}

#[derive(
    Debug, Clone, PartialEq, Eq, sub60_endpoint::Body, sub60_endpoint::Status,
)]
#[body(Json)]
#[status(StatusCode::OK)]
pub struct Response(pub Billing);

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
    /// The account or the payment method doesn't exist, or the caller can't
    /// see it.
    NotFound(error::NotFound),
    Internal(error::Internal),
}

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::PATCH;

    type Head = Path;
    type Body = Request;
    type Response = Result<Response, Error>;
}
