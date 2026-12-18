//! The `HEAD /{account}/{cache}/nar/{nar_file_name}` endpoint.
//!
//! Checks whether a NAR exists.

use http::{Method, StatusCode};
use nix_types::NarFileName;
use sub60_endpoint::{AuthScheme, PathParams};

use crate::CachePath;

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

#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    sub60_endpoint::Body,
    sub60_endpoint::Status,
)]
pub enum Response {
    /// The NAR exists.
    #[status(StatusCode::OK)]
    Exists,

    /// The NAR doesn't exist.
    #[status(StatusCode::NOT_FOUND)]
    NotFound,
}

impl sub60_endpoint::Endpoint for Endpoint {
    const AUTH_SCHEME: AuthScheme = AuthScheme::Basic;
    const METHOD: Method = Method::HEAD;

    type Head = Path;
    type Body = ();
    type Response = Result<Response, StatusCode>;
}
