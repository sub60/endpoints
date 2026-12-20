//! The `POST /payment-methods` endpoint.
//!
//! Starts adding a payment method to a billing profile. The client then submits
//! the payment method to Stripe with the response's client secret.

use http::{Method, StatusCode};
use sub60_endpoint::WithQuery;
use sub60_endpoint::format::Json;

use crate::payment_method_list;

pub type Path = payment_method_list::Path;
pub type Query = payment_method_list::Query;
pub type Error = payment_method_list::Error;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    sub60_endpoint::Body,
    sub60_endpoint::Status,
)]
#[body(Json)]
#[status(StatusCode::OK)]
#[schemars(rename = "PaymentMethodSetup")]
pub struct Response {
    /// The client secret of the Stripe SetupIntent the payment method is
    /// submitted with.
    pub client_secret: String,
}

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::POST;

    type Head = WithQuery<Path, Query>;
    type Body = ();
    type Response = Result<Response, Error>;
}
