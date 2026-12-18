//! The `PATCH /ci-bindings/{binding_id}` endpoint.
//!
//! Changes the CI jobs a binding matches.

use http::{Method, StatusCode};
use sub60_endpoint::error;
use sub60_endpoint::format::Json;
use sub60_types::{CiBinding, CiJobs};

use crate::ci_binding_delete;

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
    sub60_endpoint::Body,
)]
#[body(Json)]
#[schemars(rename = "UpdateCiBindingRequest")]
pub struct Request {
    pub jobs: CiJobs,
}

#[derive(
    Debug, Clone, PartialEq, Eq, sub60_endpoint::Body, sub60_endpoint::Status,
)]
#[body(Json)]
#[status(StatusCode::OK)]
pub struct Response(pub CiBinding);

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
    NotFound(error::NotFound),
    Internal(error::Internal),
}

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::PATCH;

    type Head = Path;
    type Body = Request;
    type Response = Result<Response, Error>;
}
