//! The `POST /billing` endpoint.
//!
//! Creates a billing profile on the free plan with the given user as owner.

use http::{Method, StatusCode};
use sub60_endpoint::WithQuery;
use sub60_endpoint::format::Json;
use sub60_types::{Billing, UserId};

pub type Path = crate::billing_list::Path;
pub type Error = crate::billing_get::Error;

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
)]
pub struct Query {
    pub owner: UserId,
}

#[derive(
    Debug, Clone, PartialEq, Eq, sub60_endpoint::Body, sub60_endpoint::Status,
)]
#[body(Json)]
#[status(StatusCode::CREATED)]
pub struct Response(pub Billing);

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::POST;

    type Head = WithQuery<Path, Query>;
    type Body = ();
    type Response = Result<Response, Error>;
}
