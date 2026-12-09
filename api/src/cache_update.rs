//! The `PATCH /caches/{cache_id}` endpoint.
//!
//! Changes a cache's settings, and returns the updated [`Cache`].

use http::Method;
use sub60_types::body::{Json, WithMessage};
use sub60_types::response::{Ok, WithStatusOf};
use sub60_types::{Cache, error};

use crate::cache_get;

pub type Path = cache_get::Path;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
#[schemars(rename = "UpdateCacheRequest")]
pub struct Request {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<u32>,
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
    NotFound(error::NotFound),
    Internal(error::Internal),
}

impl sub60_types::Endpoint for Endpoint {
    const METHOD: Method = Method::PATCH;

    type Head = Path;
    type Body = Json<Request>;
    type Response = Ok<Json<Cache>>;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
