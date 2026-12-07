//! The `DELETE /caches/{cache_id}` endpoint.
//!
//! Deletes a cache.

use http::Method;
use sub60_endpoints_common::body::{Json, WithMessage};
use sub60_endpoints_common::response::{NoContent, WithStatusOf};

use crate::{cache_get, cache_update};

pub type Path = cache_get::Path;
pub type Error = cache_update::Error;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

impl sub60_endpoints_common::Endpoint for Endpoint {
    const METHOD: Method = Method::DELETE;

    type Path = Path;
    type Request = ();
    type Response = NoContent;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
