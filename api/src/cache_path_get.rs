//! The `GET /caches/{cache_id}/paths/{store_hash}` endpoint.
//!
//! Gets one of a cache's store paths.

use http::{Method, StatusCode};
use nix_types::StoreHash;
use sub60_endpoint::format::Json;
use sub60_endpoint::{PathParams, error};
use sub60_types::{CacheId, PathInfo};

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PathParams)]
#[route("/caches/{cache_id}/paths/{store_hash}")]
pub struct Path {
    pub cache_id: CacheId,
    pub store_hash: StoreHash,
}

#[derive(
    Debug, Clone, PartialEq, Eq, sub60_endpoint::Body, sub60_endpoint::Status,
)]
#[body(Json)]
#[status(StatusCode::OK)]
pub struct Response(pub PathInfo);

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
    const METHOD: Method = Method::GET;

    type Head = Path;
    type Body = ();
    type Response = Result<Response, Error>;
}
