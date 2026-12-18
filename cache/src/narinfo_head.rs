//! The `HEAD /{account}/{cache}/{narinfo_file_name}` endpoint.
//!
//! Checks whether a NARInfo exists.

use http::{Method, StatusCode};
use sub60_endpoint::AuthScheme;

use crate::narinfo_get;

pub type Path = narinfo_get::Path;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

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
    /// The NARInfo exists.
    #[status(StatusCode::OK)]
    Exists,

    /// The NARInfo doesn't exist.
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
