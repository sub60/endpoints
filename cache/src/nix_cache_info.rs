//! The `GET /{account}/{cache}/nix-cache-info` endpoint.
//!
//! Gets a cache's `nix-cache-info`.

use http::{Method, StatusCode};
use nix_types::NixCacheInfo;
use smol_str::SmolStr;
use sub60_endpoint::format::Text;
use sub60_endpoint::{AuthScheme, PathParams};

use crate::CachePath;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

/// The path parameters of the endpoint's requests.
#[derive(Debug, Clone, PartialEq, Eq, derive_more::AsRef, PathParams)]
#[route(CachePath + "/nix-cache-info")]
pub struct Path {
    /// The cache.
    #[as_ref]
    pub cache: CachePath,
}

#[derive(
    Debug, PartialEq, Eq, sub60_endpoint::Body, sub60_endpoint::Status,
)]
#[body(Text("text/x-nix-cache-info"))]
#[status(StatusCode::OK)]
pub struct Response(pub NixCacheInfo<SmolStr>);

impl sub60_endpoint::Endpoint for Endpoint {
    const AUTH_SCHEME: AuthScheme = AuthScheme::Basic;
    const METHOD: Method = Method::GET;

    type Head = Path;
    type Body = ();
    type Response = Result<Response, StatusCode>;
}
