//! The `POST /tokens` endpoint.
//!
//! Creates a token for a personal account or a robot.

use http::Method;
use sub60_endpoints_common::body::{Json, WithMessage};
use sub60_endpoints_common::request::WithQuery;
use sub60_endpoints_common::response::{Created, WithStatusOf};
use sub60_endpoints_common::{BoundedVec, PermissionPattern, error, status};

use crate::{Expiration, MAX_PERMISSIONS, Token, TokenOwner, token_list};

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
)]
#[schemars(rename = "CreateTokenRequest")]
pub struct Request {
    pub description: String,
    pub permissions: BoundedVec<PermissionPattern, MAX_PERMISSIONS>,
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
)]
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
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    sub60_endpoints_common::Statuses,
)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum Error {
    Unauthorized(error::Unauthorized),
    /// The request's `permissions` has permissions the request's token
    /// doesn't.
    Forbidden(error::Forbidden),
    /// The token's account or robot doesn't exist, or the caller has no access
    /// to it.
    NotFound(error::NotFound),
    #[display("the ID is an org's, not a personal account's")]
    #[from(skip)]
    NotAPersonalAccount(status::BadRequest),
    #[display("the token's expiration time is in the past")]
    #[from(skip)]
    ExpiresInThePast(status::BadRequest),
    Internal(error::Internal),
}

impl sub60_endpoints_common::Endpoint for Endpoint {
    const METHOD: Method = Method::POST;

    type Head = WithQuery<Path, Query>;
    type Body = Json<Request>;
    type Response = Created<Json<Response>>;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
