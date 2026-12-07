//! The `POST /user/tokens` endpoint.
//!
//! Creates a token for the caller.

use http::Method;
use sub60_endpoints_common::body::{Json, WithMessage};
use sub60_endpoints_common::response::{Created, WithStatusOf};
use sub60_endpoints_common::{BoundedVec, Permission, error, status};

use crate::{Expiration, MAX_PERMISSIONS, Token, user_token_list};

pub type Path = user_token_list::Path;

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
#[schemars(rename = "CreateTokenRequest")]
pub struct Request {
    pub description: String,
    pub permissions: BoundedVec<Permission, MAX_PERMISSIONS>,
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
    /// The token's user or robot doesn't exist, or the caller has no access to
    /// it.
    NotFound(error::NotFound),
    #[display("the token's expiration time is in the past")]
    ExpiresInThePast(status::BadRequest),
    Internal(error::Internal),
}

impl sub60_endpoints_common::Endpoint for Endpoint {
    const METHOD: Method = Method::POST;

    type Path = Path;
    type Request = Json<Request>;
    type Response = Created<Json<Response>>;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
