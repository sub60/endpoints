//! The `POST /tokens` endpoint.
//!
//! Creates a token for a personal account or a robot.

use http::{Method, StatusCode};
use sub60_types::body::{Json, WithMessage};
use sub60_types::request::WithQuery;
use sub60_types::response::{Created, WithStatusOf};
use sub60_types::{
    BoundedVec,
    Expiration,
    PermissionPattern,
    Token,
    TokenOwner,
    Unique,
    error,
    status,
};

use crate::{MAX_PERMISSIONS, token_list};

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
    pub permissions: Unique<BoundedVec<PermissionPattern, MAX_PERMISSIONS>>,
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
    sub60_types::Statuses,
)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum Error {
    Unauthorized(error::Unauthorized),
    /// The caller can't create tokens for the account or robot.
    Forbidden(error::Forbidden),
    /// The request's `permissions` has patterns the caller doesn't hold on
    /// the token's account or robot.
    PermissionsNotHeld(PermissionsNotHeld),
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

/// The patterns of a token request that the caller doesn't hold.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    derive_more::Display,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
#[display("the caller doesn't hold every permission the token would have")]
pub struct PermissionsNotHeld {
    pub not_held: Vec<PermissionPattern>,
}

impl sub60_types::Endpoint for Endpoint {
    const METHOD: Method = Method::POST;

    type Head = WithQuery<Path, Query>;
    type Body = Json<Request>;
    type Response = Created<Json<Response>>;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}

impl sub60_types::response::Status for PermissionsNotHeld {
    const STATUS: StatusCode = StatusCode::FORBIDDEN;
}
