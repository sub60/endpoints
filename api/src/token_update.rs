//! The `PATCH /tokens/{token_id}` endpoint.
//!
//! Changes a token's description or expiration.

use http::{Method, StatusCode};
use sub60_endpoint::error;
use sub60_endpoint::format::{Json, JsonError};
use sub60_types::{Expiration, Token};

use crate::token_get;

pub type Path = token_get::Path;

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
#[schemars(rename = "UpdateTokenRequest")]
pub struct Request {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<Expiration>,
}

#[derive(
    Debug, Clone, PartialEq, Eq, sub60_endpoint::Body, sub60_endpoint::Status,
)]
#[body(Json)]
#[status(StatusCode::OK)]
pub struct Response(pub Token);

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
    /// The request's `expires_at` is in the past.
    #[display("the token's expiration time is in the past")]
    #[body(JsonError)]
    #[status(StatusCode::BAD_REQUEST)]
    ExpiresInThePast,
    Internal(error::Internal),
}

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::PATCH;

    type Head = Path;
    type Body = Request;
    type Response = Result<Response, Error>;
}
