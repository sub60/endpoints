//! The `PUT /access/{resource}/{principal}` endpoint.
//!
//! Gives a principal access to a resource, or replaces its permissions.

use http::{Method, StatusCode};
use sub60_endpoint::format::{Json, JsonError};
use sub60_endpoint::{PathParams, error};
use sub60_types::{
    Access,
    AnyResourceId,
    BoundedVec,
    OperationPattern,
    PermissionPattern,
    Principal,
    Unique,
};

use crate::MAX_PERMISSIONS;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PathParams)]
#[route("/access/{resource}/{principal}")]
pub struct Path {
    pub resource: AnyResourceId,
    pub principal: Principal,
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
#[schemars(rename = "SetAccessRequest")]
pub struct Request {
    pub permissions: Unique<BoundedVec<PermissionPattern, MAX_PERMISSIONS>>,
    pub blocked: Unique<BoundedVec<OperationPattern, MAX_PERMISSIONS>>,
}

#[derive(
    Debug, Clone, PartialEq, Eq, sub60_endpoint::Body, sub60_endpoint::Status,
)]
#[body(Json)]
#[status(StatusCode::OK)]
pub struct Response(pub Access);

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
    /// The request gives or takes away permissions the caller doesn't hold on
    /// the resource.
    PermissionsNotHeld(PermissionsNotHeld),
    /// The resource or the principal doesn't exist, or the caller has no access
    /// to the resource.
    NotFound(error::NotFound),
    #[display("the principal can't be given access to the resource")]
    #[body(JsonError)]
    #[status(StatusCode::BAD_REQUEST)]
    InvalidPrincipal,
    #[display("the ID is an org's, not a personal account's")]
    #[body(JsonError)]
    #[status(StatusCode::BAD_REQUEST)]
    NotAPersonalAccount,
    InvalidPermissions(InvalidPermissions),
    /// The principal is the org's only owner, and the request takes some of its
    /// permissions away.
    #[display("the change would leave the org without an owner")]
    #[body(JsonError)]
    #[status(StatusCode::CONFLICT)]
    LastOwner,
    /// The principal is Anyone, the request would make the cache private, but
    /// the account's plan doesn't include private caches.
    #[display("the account's plan doesn't include private caches")]
    #[body(JsonError)]
    #[status(StatusCode::FORBIDDEN)]
    PrivateCachesNotInPlan,
    Internal(error::Internal),
}

#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    derive_more::Display,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    sub60_endpoint::Body,
    sub60_endpoint::Status,
)]
#[body(JsonError)]
#[display("some of the permissions can't be given on the resource")]
#[status(StatusCode::BAD_REQUEST)]
pub struct InvalidPermissions {
    pub invalid: Vec<PermissionPattern>,
}

/// The patterns of an access change that the caller doesn't hold.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    derive_more::Display,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    sub60_endpoint::Body,
    sub60_endpoint::Status,
)]
#[body(JsonError)]
#[display(
    "the caller doesn't hold every permission the change gives or takes away"
)]
#[status(StatusCode::FORBIDDEN)]
#[schemars(rename = "AccessPermissionsNotHeld")]
pub struct PermissionsNotHeld {
    pub not_held: Vec<PermissionPattern>,
}

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::PUT;

    type Head = Path;
    type Body = Request;
    type Response = Result<Response, Error>;
}
