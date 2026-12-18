//! The `GET /{account}/{cache}/nar/{nar_file_name}` endpoint.
//!
//! Gets a NAR.
//!
//! Clients only download NARs from here if the cache's NARInfos point to it,
//! which they do with a `URL` of `nar/{nar_file_name}`.

use http::{Method, StatusCode};
use nix_types::NarFileName;
use sub60_endpoint::format::Stream;
use sub60_endpoint::{AuthScheme, PathParams};

use crate::CachePath;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint<B = ()>(core::marker::PhantomData<fn() -> B>);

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
#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    sub60_endpoint::Body,
    sub60_endpoint::Status,
)]
pub enum Response<B> {
    /// The NAR exists, and it's in the response's body.
    #[status(StatusCode::OK)]
    Found(NarBody<B>),

    /// The NAR doesn't exist.
    #[status(StatusCode::NOT_FOUND)]
    NotFound,
}

/// The body of a request or response holding a NAR.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, sub60_endpoint::Body)]
#[body(Stream("application/x-nix-nar"))]
pub struct NarBody<B>(pub B);

impl<B> sub60_endpoint::Endpoint for Endpoint<B> {
    const AUTH_SCHEME: AuthScheme = AuthScheme::Basic;
    const METHOD: Method = Method::GET;

    type Head = Path;
    type Body = ();
    type Response = Result<Response<B>, StatusCode>;
}
