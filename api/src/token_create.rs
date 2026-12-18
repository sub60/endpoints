//! The `POST /tokens` endpoint.
//!
//! Creates a token for a personal account or a robot.

use http::{Method, StatusCode};
use sub60_endpoint::format::{Json, JsonError};
use sub60_endpoint::{WithQuery, error};
use sub60_types::{Expiration, Token, TokenOwner};

use crate::token_list;

pub type Path = token_list::Path;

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
    pub owner: TokenOwner,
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
)]
#[body(Json)]
#[schemars(rename = "CreateTokenRequest")]
pub struct Request {
    pub description: String,
    pub expires_at: Expiration,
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
#[status(StatusCode::CREATED)]
#[schemars(rename = "NewToken")]
pub struct Response {
    #[serde(flatten)]
    pub token: Token,
    pub secret: String,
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
    /// The caller can't create tokens for the account or robot.
    Forbidden(error::Forbidden),
    /// The token's account or robot doesn't exist, or the caller has no access
    /// to it.
    NotFound(error::NotFound),
    #[display("the ID is an org's, not a personal account's")]
    #[body(JsonError)]
    #[status(StatusCode::BAD_REQUEST)]
    NotAPersonalAccount,
    #[display("the token's expiration time is in the past")]
    #[body(JsonError)]
    #[status(StatusCode::BAD_REQUEST)]
    ExpiresInThePast,
    Internal(error::Internal),
}

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::POST;

    type Head = WithQuery<Path, Query>;
    type Body = Request;
    type Response = Result<Response, Error>;
}
