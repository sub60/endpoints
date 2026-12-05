//! The `PATCH /grants/{grant_id}` endpoint.
//!
//! Changes a grant's permissions.

use http::Method;
use sub60_endpoints_common::body::{Json, WithMessage};
use sub60_endpoints_common::response::{Ok, WithStatusOf};
use sub60_endpoints_common::{PathParams, Permissions, error, status};

use crate::{Grant, GrantId, InvalidGrantPermissions};

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PathParams)]
#[route("/grants/{grant_id}")]
pub struct Path {
    pub grant_id: GrantId,
}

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
#[schemars(rename = "UpdateGrantRequest")]
pub struct Request {
    pub permissions: Permissions,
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
    Forbidden(error::Forbidden),
    NotFound(error::NotFound),
    InvalidPermissions(InvalidGrantPermissions),
    /// The grant is the only one giving an org's owner every permission, and
    /// the request takes some away.
    #[display("the change would leave the org without an owner")]
    LastOwner(status::Conflict),
    Internal(error::Internal),
}

impl sub60_endpoints_common::Endpoint for Endpoint {
    const METHOD: Method = Method::PATCH;

    type Path = Path;
    type Request = Json<Request>;
    type Response = Ok<Json<Grant>>;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
