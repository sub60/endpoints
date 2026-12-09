//! The `PUT /{account}/{cache}/nar/{nar_file_name}` endpoint.
//!
//! Uploads a NAR.
//!
//! The server refuses NARs whose SHA-256 hash isn't the one in their file name
//! with a `400 Bad Request`.

use http::{Method, StatusCode};
use sub60_types::response::{Created, NoContent};

use crate::nar_get::NarBody;
use crate::nar_head;

pub type Path = nar_head::Path;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(Debug, Copy, Clone, PartialEq, Eq, sub60_types::Alternatives)]
pub enum Response {
    /// The NAR was stored.
    Created(Created),

    /// The NAR already existed, and was left as is.
    AlreadyExists(NoContent),
}

impl sub60_types::Endpoint for Endpoint {
    const METHOD: Method = Method::PUT;

    type Head = Path;
    type Body = NarBody;
    type Response = Response;
    type Error = StatusCode;
}
