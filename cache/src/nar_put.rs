//! The `PUT /{account}/{cache}/nar/{nar_file_name}` endpoint.
//!
//! Uploads a NAR.
//!
//! The server refuses NARs whose SHA-256 hash isn't the one in their file name
//! with a `400 Bad Request`.

use http::{Method, StatusCode};
use sub60_endpoint::AuthScheme;

use crate::nar_get::NarBody;
use crate::nar_head;

pub type Path = nar_head::Path;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint<B = ()>(core::marker::PhantomData<fn() -> B>);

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
    /// The NAR was stored.
    #[status(StatusCode::CREATED)]
    Created,

    /// The NAR already existed, and was left as is.
    #[status(StatusCode::NO_CONTENT)]
    AlreadyExists,
}

impl<B> sub60_endpoint::Endpoint for Endpoint<B> {
    const AUTH_SCHEME: AuthScheme = AuthScheme::Basic;
    const METHOD: Method = Method::PUT;

    type Head = Path;
    type Body = NarBody<B>;
    type Response = Result<Response, StatusCode>;
}
