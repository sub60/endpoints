//! The `GET /invoices/{invoice_id}/pdf` endpoint.
//!
//! Gets an invoice as a PDF document.

use bytes::Bytes;
use http::{Method, StatusCode};
use sub60_endpoint::format::Binary;
use sub60_endpoint::{PathParams, error};
use sub60_types::InvoiceId;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PathParams)]
#[route("/invoices/{invoice_id}/pdf")]
pub struct Path {
    pub invoice_id: InvoiceId,
}

#[derive(
    Debug, Clone, PartialEq, Eq, sub60_endpoint::Body, sub60_endpoint::Status,
)]
#[body(Binary("application/pdf"))]
#[status(StatusCode::OK)]
pub struct Response(pub Bytes);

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
    Internal(error::Internal),
}

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::GET;

    type Head = Path;
    type Body = ();
    type Response = Result<Response, Error>;
}
