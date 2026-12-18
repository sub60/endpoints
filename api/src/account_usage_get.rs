//! The `GET /accounts/{account_id}/usage` endpoint.
//!
//! Gets an account's usage of each product.

use http::{Method, StatusCode};
use sub60_endpoint::format::Json;
use sub60_endpoint::{PathParams, error};
use sub60_types::{AccountId, Timestamp};

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PathParams)]
#[route("/accounts/{account_id}/usage")]
pub struct Path {
    pub account_id: AccountId,
}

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
#[schemars(rename = "AccountUsage")]
pub struct Response {
    pub caches: CachesUsage,
}

#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
pub struct CachesUsage {
    /// The total byte size of the account's caches, counting each NAR once even
    /// if it's shared by several caches.
    pub bytes: u64,
    /// The time the usage was measured at.
    pub measured_at: Timestamp,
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
    Internal(error::Internal),
}

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::GET;

    type Head = Path;
    type Body = ();
    type Response = Result<Response, Error>;
}
