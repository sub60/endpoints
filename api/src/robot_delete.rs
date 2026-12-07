//! The `DELETE /robots/{robot_id}` endpoint.
//!
//! Deletes a robot with its tokens and CI bindings, and removes its access.

use http::Method;
use sub60_endpoints_common::body::{Json, WithMessage};
use sub60_endpoints_common::response::{NoContent, WithStatusOf};

use crate::{robot_get, robot_update};

pub type Path = robot_get::Path;
pub type Error = robot_update::Error;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

impl sub60_endpoints_common::Endpoint for Endpoint {
    const METHOD: Method = Method::DELETE;

    type Path = Path;
    type Request = ();
    type Response = NoContent;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
