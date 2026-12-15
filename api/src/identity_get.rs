//! The `GET /identities/{identity_id}` endpoint.
//!
//! Gets an identity.

use http::Method;
use sub60_types::body::{Json, WithMessage};
use sub60_types::response::{Ok, WithStatusOf};
use sub60_types::{Identity, IdentityId, PathParams, error};

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PathParams)]
#[route("/identities/{identity_id}")]
pub struct Path {
    pub identity_id: IdentityId,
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
    Internal(error::Internal),
}

impl sub60_types::Endpoint for Endpoint {
    const METHOD: Method = Method::GET;

    type Head = Path;
    type Body = ();
    type Response = Ok<Json<Identity>>;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
