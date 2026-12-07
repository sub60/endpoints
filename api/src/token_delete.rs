//! The `DELETE /tokens/{token_id}` endpoint.
//!
//! Revokes a token.

use http::Method;
use sub60_endpoints_common::body::{Json, WithMessage};
use sub60_endpoints_common::response::{NoContent, WithStatusOf};

use crate::token_get;

pub type Path = token_get::Path;
pub type Error = token_get::Error;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

impl sub60_endpoints_common::Endpoint for Endpoint {
    const METHOD: Method = Method::DELETE;

    type Path = Path;
    type Request = ();
    type Response = NoContent;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
