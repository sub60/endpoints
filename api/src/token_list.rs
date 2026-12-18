//! The `GET /tokens` endpoint.
//!
//! Lists an account's or a robot's tokens, newest first.

use core::num::NonZeroU16;

use http::{Method, StatusCode};
use sub60_endpoint::format::Json;
use sub60_endpoint::{PathParams, WithQuery, error};
use sub60_types::{Cursor, Token, TokenOwner};

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PathParams)]
#[route("/tokens")]
pub struct Path;

#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
pub struct Query {
    pub owner: TokenOwner,
    pub limit: NonZeroU16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<Cursor>,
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
#[schemars(rename = "TokenList")]
pub struct Response {
    pub tokens: Vec<Token>,
    pub next_cursor: Option<Cursor>,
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
    /// The tokens' account or robot doesn't exist, or the caller has no access
    /// to it.
    NotFound(error::NotFound),
    InvalidCursor(error::InvalidCursor),
    Internal(error::Internal),
}

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::GET;

    type Head = WithQuery<Path, Query>;
    type Body = ();
    type Response = Result<Response, Error>;
}
