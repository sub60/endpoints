//! The `DELETE /payment-methods/{payment_method_id}` endpoint.
//!
//! Removes a payment method from its billing profile.

use http::{Method, StatusCode};
use sub60_endpoint::format::JsonError;
use sub60_endpoint::{NoContent, PathParams, error};
use sub60_types::PaymentMethodId;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PathParams)]
#[route("/payment-methods/{payment_method_id}")]
pub struct Path {
    pub payment_method_id: PaymentMethodId,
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
    /// The payment method doesn't exist, or the caller can't see it.
    NotFound(error::NotFound),
    #[display(
        "removing the default payment method would leave the billing profile \
         without a default"
    )]
    #[body(JsonError)]
    #[status(StatusCode::CONFLICT)]
    DefaultPaymentMethod,
    #[display(
        "removing the payment method would leave the subscription with \
         nothing to charge"
    )]
    #[body(JsonError)]
    #[status(StatusCode::CONFLICT)]
    PaymentMethodInUse,
    Internal(error::Internal),
}

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::DELETE;

    type Head = Path;
    type Body = ();
    type Response = Result<NoContent, Error>;
}
