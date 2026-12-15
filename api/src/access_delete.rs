//! The `DELETE /access/{resource}/{principal}` endpoint.
//!
//! Removes a principal's access to a resource.

use http::Method;
use sub60_types::body::{Json, WithMessage};
use sub60_types::response::{NoContent, WithStatusOf};
use sub60_types::{error, status};

use crate::access_put;

pub type Path = access_put::Path;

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
    /// The principal's access has permissions the caller doesn't hold on the
    /// resource.
    PermissionsNotHeld(access_put::PermissionsNotHeld),
    /// The caller or the principal has no access to the resource, or the
    /// resource doesn't exist.
    NotFound(error::NotFound),
    #[display("the principal's access to the resource can't be removed")]
    #[from(skip)]
    InvalidPrincipal(status::BadRequest),
    /// The principal is an org's only owner.
    #[display("removing the access would leave the org without an owner")]
    #[from(skip)]
    LastOwner(status::Conflict),
    /// The principal is Anyone, and the account's plan doesn't include private
    /// caches.
    #[display("the account's plan doesn't include private caches")]
    #[from(skip)]
    PrivateCachesNotInPlan(status::Forbidden),
    Internal(error::Internal),
}

impl sub60_types::Endpoint for Endpoint {
    const METHOD: Method = Method::DELETE;

    type Head = Path;
    type Body = ();
    type Response = NoContent;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
