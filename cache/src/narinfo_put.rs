//! The `PUT /{account}/{cache}/{narinfo_file_name}` endpoint.
//!
//! Uploads a NARInfo.
//!
//! Its NAR must already have been uploaded.

use http::{Method, StatusCode};
use sub60_endpoint::AuthScheme;

use crate::narinfo_get::{self, NarInfoBody};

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
    /// The NARInfo was stored.
    #[status(StatusCode::CREATED)]
    Created,

    /// The NARInfo already existed, and was left as is.
    #[status(StatusCode::OK)]
    AlreadyExists,
}

impl sub60_endpoint::Endpoint for Endpoint {
    const AUTH_SCHEME: AuthScheme = AuthScheme::Basic;
    const METHOD: Method = Method::PUT;

    type Head = Path;
    type Body = NarInfoBody;
    type Response = Result<Response, StatusCode>;
}
