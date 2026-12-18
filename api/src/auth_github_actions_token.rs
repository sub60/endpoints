//! The `POST /auth/github/actions/token` endpoint.
//!
//! Exchanges the OIDC token of a GitHub Actions job for a token.

use http::{Method, StatusCode};
use sub60_endpoint::format::{Json, JsonError};
use sub60_endpoint::{PathParams, error};
use sub60_types::Timestamp;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PathParams)]
#[route("/auth/github/actions/token")]
pub struct Path;

#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    sub60_endpoint::Body,
)]
#[body(Json)]
#[schemars(rename = "GitHubActionsAuthRequest")]
pub struct Request {
    /// The OIDC token the job got from GitHub, requested with the server's
    /// origin as its audience.
    pub token: String,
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
#[schemars(rename = "GitHubActionsAuthResponse")]
pub struct Response {
    /// The token to authenticate requests with, as a bearer token in their
    /// `Authorization` header.
    pub token: String,

    /// The time the token stops being valid.
    pub expires_at: Timestamp,
}

#[derive(
    Debug,
    derive_more::Display,
    derive_more::From,
    sub60_endpoint::Body,
    sub60_endpoint::Status,
)]
pub enum Error {
    /// The OIDC token isn't a valid one for this server, e.g. because it has
    /// expired, it wasn't signed by GitHub Actions, or its audience isn't the
    /// server's origin.
    InvalidToken(TokenRejection),
    /// The job can't access any cache.
    #[display("the job can't access any cache")]
    #[body(JsonError)]
    #[status(StatusCode::FORBIDDEN)]
    NoAccess,
    Internal(error::Internal),
}

#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    derive_more::Display,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    sub60_endpoint::Body,
    sub60_endpoint::Status,
)]
#[body(JsonError, name = "invalid_token")]
#[display("the token is invalid: {reason}")]
#[status(StatusCode::UNAUTHORIZED)]
pub struct TokenRejection {
    pub reason: String,
}

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::POST;

    type Head = Path;
    type Body = Request;
    type Response = Result<Response, Error>;
}
