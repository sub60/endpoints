//! The `GET /{account}/{cache}/{narinfo_file_name}` endpoint.
//!
//! Gets a NARInfo.

use http::{Method, StatusCode};
use nix_types::{NarInfo, NarInfoFileName};
use sub60_endpoint::format::Text;
use sub60_endpoint::{AuthScheme, PathParams};

use crate::CachePath;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

/// The path parameters of the endpoint's requests.
#[derive(Debug, Clone, PartialEq, Eq, derive_more::AsRef, PathParams)]
#[route(CachePath + "/{narinfo_file_name}")]
pub struct Path {
    /// The cache the NARInfo is in.
    #[as_ref]
    pub cache: CachePath,

    /// The NARInfo's file name.
    pub narinfo_file_name: NarInfoFileName,
}

/// The responses of the endpoint.
#[derive(
    Debug, PartialEq, Eq, sub60_endpoint::Body, sub60_endpoint::Status,
)]
#[expect(clippy::large_enum_variant)]
pub enum Response {
    /// The NARInfo, signed with the cache's key.
    #[status(StatusCode::OK)]
    Found(NarInfoBody),

    /// The NARInfo doesn't exist.
    #[status(StatusCode::NOT_FOUND)]
    NotFound,
}

/// The body of a request or response holding a NARInfo.
#[derive(Debug, PartialEq, Eq, sub60_endpoint::Body)]
#[body(Text("text/x-nix-narinfo"))]
pub struct NarInfoBody(pub NarInfo<String>);

impl sub60_endpoint::Endpoint for Endpoint {
    const AUTH_SCHEME: AuthScheme = AuthScheme::Basic;
    const METHOD: Method = Method::GET;

    type Head = Path;
    type Body = ();
    type Response = Result<Response, StatusCode>;
}
