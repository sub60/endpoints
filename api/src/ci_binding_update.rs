//! The `PATCH /ci-bindings/{binding_id}` endpoint.
//!
//! Changes the CI jobs a binding matches.

use http::Method;
use sub60_endpoints_common::body::{Json, WithMessage};
use sub60_endpoints_common::error;
use sub60_endpoints_common::response::{Ok, WithStatusOf};

use crate::{CiBinding, CiJobs, ci_binding_delete};

pub type Path = ci_binding_delete::Path;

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
#[schemars(rename = "UpdateCiBindingRequest")]
pub struct Request {
    pub jobs: CiJobs,
}

#[derive(
    Debug,
    derive_more::Display,
    derive_more::From,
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
    const METHOD: Method = Method::PATCH;

    type Head = Path;
    type Body = Json<Request>;
    type Response = Ok<Json<CiBinding>>;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
