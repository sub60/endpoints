//! The `PATCH /tokens/{token_id}` endpoint.
//!
//! Changes a token's description or expiration.

use http::Method;
use sub60_types::body::{Json, WithMessage};
use sub60_types::response::{Ok, WithStatusOf};
use sub60_types::{Expiration, Token, error, status};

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
)]
#[schemars(rename = "UpdateTokenRequest")]
pub struct Request {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<Expiration>,
}

#[derive(
    Debug,
    derive_more::Display,
    derive_more::From,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    sub60_types::Statuses,
)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum Error {
    Unauthorized(error::Unauthorized),
    Forbidden(error::Forbidden),
    NotFound(error::NotFound),
    /// The request's `expires_at` is in the past.
    #[display("the token's expiration time is in the past")]
    #[from(skip)]
    ExpiresInThePast(status::BadRequest),
    Internal(error::Internal),
}

impl sub60_types::Endpoint for Endpoint {
    const METHOD: Method = Method::PATCH;

    type Head = Path;
    type Body = Json<Request>;
    type Response = Ok<Json<Token>>;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
