use http::StatusCode;
use sub60_endpoints_common::{
    AnyResourceId,
    Blocked,
    PermissionPattern,
    Timestamp,
};

use crate::Principal;

/// A principal's access to a resource.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
pub struct Access {
    pub parent_id: AnyResourceId,
    pub principal: Principal,
    pub permissions: Vec<PermissionPattern>,
    pub blocked: Vec<Blocked>,
    pub created_by: Principal,
    pub created_at: Timestamp,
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

impl sub60_endpoints_common::response::Status for InvalidPermissions {
    const STATUS: StatusCode = StatusCode::BAD_REQUEST;
}
