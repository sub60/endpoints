//! The `POST /invoices/{invoice_id}/pay` endpoint.
//!
//! Pays an open invoice.

use http::{Method, StatusCode};
use sub60_endpoint::format::{Json, JsonError};
use sub60_endpoint::{PathParams, error};
use sub60_types::{Invoice, InvoiceId, PaymentMethodId};

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PathParams)]
#[route("/invoices/{invoice_id}/pay")]
pub struct Path {
    pub invoice_id: InvoiceId,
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
#[schemars(rename = "PayInvoiceRequest")]
pub struct Request {
    /// The ID of the payment method to charge.
    pub payment_method_id: PaymentMethodId,
}

#[derive(
    Debug, Clone, PartialEq, Eq, sub60_endpoint::Body, sub60_endpoint::Status,
)]
#[body(Json)]
pub enum Response {
    #[status(StatusCode::OK)]
    Charged(Invoice),
    #[status(StatusCode::ACCEPTED)]
    ConfirmationRequired(ChargeConfirmation),
}

/// A charge waiting for the customer to confirm it with Stripe.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
pub struct ChargeConfirmation {
    /// The client secret of the Stripe PaymentIntent the charge is confirmed
    /// with.
    pub stripe_client_secret: String,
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
    /// The invoice or the payment method doesn't exist, or the caller can't see
    /// it.
    NotFound(error::NotFound),
    #[display("the invoice isn't open")]
    #[body(JsonError)]
    #[status(StatusCode::CONFLICT)]
    InvoiceNotOpen,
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
