//! The `POST /payment-methods` endpoint.
//!
//! Starts adding a payment method to an account. The client then submits the
//! payment method to Stripe with the response's client secret.

use http::Method;
use sub60_endpoints_common::body::{Json, WithMessage};
use sub60_endpoints_common::request::WithQuery;
use sub60_endpoints_common::response::{Ok, WithStatusOf};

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
)]
#[schemars(rename = "PaymentMethodSetup")]
pub struct Response {
    /// The client secret of the Stripe SetupIntent the payment method is
    /// submitted with.
    pub client_secret: String,
}

impl sub60_endpoints_common::Endpoint for Endpoint {
    const METHOD: Method = Method::POST;

    type Head = WithQuery<Path, Query>;
    type Body = ();
    type Response = Ok<Json<Response>>;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
