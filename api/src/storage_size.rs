//! The `GET /storage-size` endpoint.
//!
//! Gets the number of bytes stored across all caches.

use http::{Method, StatusCode};
use sub60_endpoint::format::Json;
use sub60_endpoint::{PathParams, error};

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PathParams)]
#[route("/storage-size")]
pub struct Path;

#[derive(
    Debug,
    PartialEq,
    Eq,
    serde::Serialize,
    schemars::JsonSchema,
    sub60_endpoint::Body,
    sub60_endpoint::Status,
)]
#[body(Json)]
#[status(StatusCode::OK)]
#[schemars(rename = "StorageSizeResponse")]
pub struct Response {
    /// The number of bytes stored across all caches, counting each NAR once
    /// however many caches reference it, plus every NARInfo.
    pub bytes: u64,
}

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::GET;

    type Head = Path;
    type Body = ();
    type Response = Result<Response, error::Internal>;
}
