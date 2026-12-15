//! The `DELETE /identities/{identity_id}` endpoint.
//!
//! Unlinks a way to log in from its user.

use http::Method;
use sub60_types::body::{Json, WithMessage};
use sub60_types::response::{NoContent, WithStatusOf};
use sub60_types::{error, status};

use crate::identity_get;

pub type Path = identity_get::Path;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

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
    #[display("the identity is the user's only way to log in")]
    #[from(skip)]
    LastIdentity(status::Conflict),
    Internal(error::Internal),
}

impl sub60_types::Endpoint for Endpoint {
    const METHOD: Method = Method::DELETE;

    type Head = Path;
    type Body = ();
    type Response = NoContent;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
