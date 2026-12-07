//! The `POST /robots/{robot_id}/ci-bindings` endpoint.
//!
//! Lets CI jobs authenticate as a robot.

use http::Method;
use sub60_endpoints_common::body::{Json, WithMessage};
use sub60_endpoints_common::response::{Created, WithStatusOf};
use sub60_endpoints_common::{BoundedVec, Permission, error};

use crate::{CiBinding, CiJobs, MAX_PERMISSIONS, robot_ci_binding_list};

pub type Path = robot_ci_binding_list::Path;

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
#[schemars(rename = "CreateCiBindingRequest")]
pub struct Request {
    pub jobs: CiJobs,
    pub permissions: BoundedVec<Permission, MAX_PERMISSIONS>,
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
    Internal(error::Internal),
}

impl sub60_endpoints_common::Endpoint for Endpoint {
    const METHOD: Method = Method::POST;

    type Path = Path;
    type Request = Json<Request>;
    type Response = Created<Json<CiBinding>>;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
