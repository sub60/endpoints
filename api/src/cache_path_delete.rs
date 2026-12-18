//! The `POST /caches/{cache_id}/paths/delete` endpoint.
//!
//! Deletes store paths from a cache.

use http::{Method, StatusCode};
use nix_types::StoreHash;
use sub60_endpoint::PathParams;
use sub60_endpoint::format::Json;
use sub60_types::{BoundedVec, CacheId};

/// The maximum number of paths a request can delete.
pub const MAX_PATHS: usize = 1000;

pub type Error = crate::cache_path_get::Error;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PathParams)]
#[route("/caches/{cache_id}/paths/delete")]
pub struct Path {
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
#[schemars(rename = "DeletePathsRequest")]
pub struct Request {
    pub store_hashes: BoundedVec<StoreHash, MAX_PATHS>,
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
    sub60_endpoint::Status,
)]
#[body(Json)]
#[status(StatusCode::OK)]
#[schemars(rename = "DeletedPaths")]
pub struct Response {
    /// The hashes of the deleted paths.
    pub deleted: Vec<StoreHash>,
}

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::POST;

    type Head = Path;
    type Body = Request;
    type Response = Result<Response, Error>;
}
