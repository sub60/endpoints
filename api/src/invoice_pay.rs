//! The `POST /invoices/{invoice_id}/pay` endpoint.
//!
//! Pays an open invoice.

use http::Method;
use sub60_types::body::{Json, WithMessage};
use sub60_types::response::{Accepted, Ok, WithStatusOf};
use sub60_types::{
    Invoice,
    InvoiceId,
    PathParams,
    PaymentMethodId,
    error,
    status,
};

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
)]
#[schemars(rename = "PayInvoiceRequest")]
pub struct Request {
    /// The ID of the payment method to charge.
    pub payment_method_id: PaymentMethodId,
}

#[derive(Debug, Clone, PartialEq, Eq, sub60_types::Alternatives)]
pub enum Response {
    Charged(Ok<Json<Invoice>>),
    ConfirmationRequired(Accepted<Json<ChargeConfirmation>>),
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
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    sub60_types::Statuses,
)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum Error {
    Unauthorized(error::Unauthorized),
    Forbidden(error::Forbidden),
    /// The invoice or the payment method doesn't exist, or the caller can't see
    /// it.
    NotFound(error::NotFound),
    #[display("the invoice isn't open")]
    #[from(skip)]
    InvoiceNotOpen(status::Conflict),
    /// The charge was declined.
    #[display("the payment failed: {}", _0.reason)]
    PaymentFailed(error::DeclinedCharge),
    Internal(error::Internal),
}

impl sub60_types::Endpoint for Endpoint {
    const METHOD: Method = Method::POST;

    type Head = Path;
    type Body = Json<Request>;
    type Response = Response;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
