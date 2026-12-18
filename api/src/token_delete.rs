//! The `DELETE /tokens/{token_id}` endpoint.
//!
//! Revokes a token.

use http::Method;
use sub60_endpoint::NoContent;

use crate::token_get;

pub type Path = token_get::Path;
pub type Error = token_get::Error;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::DELETE;

    type Head = Path;
    type Body = ();
    type Response = Result<NoContent, Error>;
}
