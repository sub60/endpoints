//! The `DELETE /access/{resource}/{principal}` endpoint.
//!
//! Removes a principal's access to a resource.

use http::{Method, StatusCode};
use sub60_endpoint::format::JsonError;
use sub60_endpoint::{NoContent, error};

use crate::access_set;

pub type Path = access_set::Path;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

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
    /// The principal's access has permissions the caller doesn't hold on the
    /// resource.
    PermissionsNotHeld(access_set::PermissionsNotHeld),
    /// The caller or the principal has no access to the resource, or the
    /// resource doesn't exist.
    NotFound(error::NotFound),
    #[display("the principal's access to the resource can't be removed")]
    #[body(JsonError)]
    #[status(StatusCode::BAD_REQUEST)]
    InvalidPrincipal,
    LastOwner(LastOwner),
    /// The principal is Anyone, and the account's plan doesn't include private
    /// caches.
    #[display("the account's plan doesn't include private caches")]
    #[body(JsonError)]
    #[status(StatusCode::FORBIDDEN)]
    PrivateCachesNotInPlan,
    Internal(error::Internal),
}

/// The change would leave a resource without an owner.
#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    Hash,
    derive_more::Display,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    sub60_endpoint::Body,
    sub60_endpoint::Status,
)]
#[body(JsonError)]
#[display("the change would leave the resource without an owner")]
#[status(StatusCode::CONFLICT)]
pub struct LastOwner;

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::DELETE;

    type Head = Path;
    type Body = ();
    type Response = Result<NoContent, Error>;
}
