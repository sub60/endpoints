//! The `GET /{account}/{cache}/nar/{nar_file_name}` endpoint.
//!
//! Gets a NAR.
//!
//! Clients only download NARs from here if the cache's NARInfos point to it,
//! which they do with a `URL` of `nar/{nar_file_name}`.

use http::{Method, StatusCode};
use nix_types::NarFileName;
use sub60_types::body::Body;
use sub60_types::response::{NotFound, Ok};
use sub60_types::{Alternatives, CachePath, PathParams};

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

/// The path parameters of the endpoint's requests.
#[derive(Debug, Clone, PartialEq, Eq, derive_more::AsRef, PathParams)]
#[route(CachePath + "/nar/{nar_file_name}")]
pub struct Path {
    /// The cache the NAR is in.
    #[as_ref]
    pub cache: CachePath,

    /// The NAR's file name.
    pub nar_file_name: NarFileName,
}

/// The responses of the endpoint.
///
/// A NAR is streamed, so the server builds the `Found` response itself instead
/// of encoding it.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Alternatives)]
pub enum Response {
    /// The NAR exists, and it's in the response's body.
    Found(Ok<NarBody>),

    /// The NAR doesn't exist.
    NotFound(NotFound),
}

/// The body of a request or response holding a NAR.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq)]
pub struct NarBody;

impl sub60_types::Endpoint for Endpoint {
    const METHOD: Method = Method::GET;

    type Head = Path;
    type Body = ();
    type Response = Response;
    type Error = StatusCode;
}

impl Body for NarBody {
    const MEDIA_TYPE: Option<&'static str> = Some("application/x-nix-nar");

    #[inline]
    fn schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({ "type": "string", "format": "binary" })
    }
}
