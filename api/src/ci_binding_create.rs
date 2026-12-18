//! The `POST /ci-bindings` endpoint.
//!
//! Lets CI jobs get access to a cache.

use http::{Method, StatusCode};
use sub60_endpoint::format::{Json, JsonError};
use sub60_endpoint::{WithQuery, error};
use sub60_types::{BoundedVec, CacheId, CiBinding, CiJobs, Operation, Unique};

use crate::{MAX_PERMISSIONS, ci_binding_list};

pub type Path = ci_binding_list::Path;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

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
pub struct Query {
    pub cache_id: CacheId,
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
#[schemars(rename = "CreateCiBindingRequest")]
pub struct Request {
    pub jobs: CiJobs,
    pub permissions: Unique<BoundedVec<Operation, MAX_PERMISSIONS>>,
}

#[derive(
    Debug, Clone, PartialEq, Eq, sub60_endpoint::Body, sub60_endpoint::Status,
)]
#[body(Json)]
#[status(StatusCode::CREATED)]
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
    /// The caller can't create the binding or can't perform one of the
    /// operations the binding would allow on the cache.
    Forbidden(error::Forbidden),
    NotFound(error::NotFound),
    InvalidOperations(InvalidOperations),
    Internal(error::Internal),
}

/// [`Request::permissions`] lists operations on kinds of resources that can't
/// be in a cache.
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
    "a CI binding can only allow operations on a cache and its resources"
)]
#[status(StatusCode::BAD_REQUEST)]
pub struct InvalidOperations {
    pub invalid: Vec<Operation>,
}

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::POST;

    type Head = WithQuery<Path, Query>;
    type Body = Request;
    type Response = Result<Response, Error>;
}
