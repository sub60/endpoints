//! The `DELETE /ci-bindings/{binding_id}` endpoint.
//!
//! Stops CI jobs from authenticating as a robot through a binding.

use http::Method;
use sub60_endpoints_common::body::{Json, WithMessage};
use sub60_endpoints_common::response::{NoContent, WithStatusOf};
use sub60_endpoints_common::{CiBindingId, PathParams};

pub type Error = crate::ci_binding_update::Error;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PathParams)]
#[route("/ci-bindings/{binding_id}")]
pub struct Path {
    pub binding_id: CiBindingId,
}

impl sub60_endpoints_common::Endpoint for Endpoint {
    const METHOD: Method = Method::DELETE;

    type Path = Path;
    type Request = ();
    type Response = NoContent;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
