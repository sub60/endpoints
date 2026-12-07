//! The `GET /invoices/{invoice_id}/pdf` endpoint.
//!
//! Gets an invoice as a PDF document.

use http::Method;
use sub60_endpoints_common::body::{Json, Pdf, WithMessage};
use sub60_endpoints_common::response::{Ok, WithStatusOf};
use sub60_endpoints_common::{InvoiceId, PathParams, error};

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PathParams)]
#[route("/invoices/{invoice_id}/pdf")]
pub struct Path {
    pub invoice_id: InvoiceId,
}

#[derive(
    Debug,
    derive_more::Display,
    derive_more::From,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    sub60_endpoints_common::Statuses,
)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum Error {
    Unauthorized(error::Unauthorized),
    Forbidden(error::Forbidden),
    NotFound(error::NotFound),
    Internal(error::Internal),
}

impl sub60_endpoints_common::Endpoint for Endpoint {
    const METHOD: Method = Method::GET;

    type Head = Path;
    type Body = ();
    type Response = Ok<Pdf>;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
