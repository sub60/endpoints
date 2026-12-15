//! The `POST /ci-bindings` endpoint.
//!
//! Lets CI jobs get access to a cache.

use http::{Method, StatusCode};
use sub60_types::body::{Json, WithMessage};
use sub60_types::request::WithQuery;
use sub60_types::response::{Created, WithStatusOf};
use sub60_types::{
    BoundedVec,
    CacheId,
    CiBinding,
    CiJobs,
    Operation,
    Unique,
    error,
};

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
)]
#[schemars(rename = "CreateCiBindingRequest")]
pub struct Request {
    pub jobs: CiJobs,
    pub permissions: Unique<BoundedVec<Operation, MAX_PERMISSIONS>>,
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
)]
#[display(
    "a CI binding can only allow operations on a cache and its resources"
)]
pub struct InvalidOperations {
    pub invalid: Vec<Operation>,
}

impl sub60_types::Endpoint for Endpoint {
    const METHOD: Method = Method::POST;

    type Head = WithQuery<Path, Query>;
    type Body = Json<Request>;
    type Response = Created<Json<CiBinding>>;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}

impl sub60_types::response::Status for InvalidOperations {
    const STATUS: StatusCode = StatusCode::BAD_REQUEST;
}
