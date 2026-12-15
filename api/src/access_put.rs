//! The `PUT /access/{resource}/{principal}` endpoint.
//!
//! Gives a principal access to a resource, or replaces its permissions.

use http::{Method, StatusCode};
use sub60_types::body::{Json, WithMessage};
use sub60_types::response::{Ok, WithStatusOf};
use sub60_types::{
    Access,
    AnyResourceId,
    BoundedVec,
    OperationPattern,
    PathParams,
    PermissionPattern,
    Principal,
    Unique,
    error,
    status,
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
)]
#[schemars(rename = "PutAccessRequest")]
pub struct Request {
    pub permissions: Unique<BoundedVec<PermissionPattern, MAX_PERMISSIONS>>,
    pub blocked: Unique<BoundedVec<OperationPattern, MAX_PERMISSIONS>>,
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
    /// The request gives or takes away permissions the caller doesn't hold on
    /// the resource.
    PermissionsNotHeld(PermissionsNotHeld),
    /// The resource or the principal doesn't exist, or the caller has no access
    /// to the resource.
    NotFound(error::NotFound),
    #[display("the principal can't be given access to the resource")]
    #[from(skip)]
    InvalidPrincipal(status::BadRequest),
    #[display("the ID is an org's, not a personal account's")]
    #[from(skip)]
    NotAPersonalAccount(status::BadRequest),
    InvalidPermissions(InvalidPermissions),
    /// The principal is the org's only owner, and the request takes some of its
    /// permissions away.
    #[display("the change would leave the org without an owner")]
    #[from(skip)]
    LastOwner(status::Conflict),
    /// The principal is Anyone, the request would make the cache private, but
    /// the account's plan doesn't include private caches.
    #[display("the account's plan doesn't include private caches")]
    #[from(skip)]
    PrivateCachesNotInPlan(status::Forbidden),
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
)]
#[display("some of the permissions can't be given on the resource")]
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
)]
#[display(
    "the caller doesn't hold every permission the change gives or takes away"
)]
#[schemars(rename = "AccessPermissionsNotHeld")]
pub struct PermissionsNotHeld {
    pub not_held: Vec<PermissionPattern>,
}

impl sub60_types::Endpoint for Endpoint {
    const METHOD: Method = Method::PUT;

    type Head = Path;
    type Body = Json<Request>;
    type Response = Ok<Json<Access>>;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}

impl sub60_types::response::Status for InvalidPermissions {
    const STATUS: StatusCode = StatusCode::BAD_REQUEST;
}

impl sub60_types::response::Status for PermissionsNotHeld {
    const STATUS: StatusCode = StatusCode::FORBIDDEN;
}
