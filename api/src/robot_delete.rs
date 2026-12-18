//! The `DELETE /robots/{robot_id}` endpoint.
//!
//! Deletes a robot with its tokens and CI bindings, and removes its access.

use http::Method;
use sub60_endpoint::NoContent;

use crate::{robot_get, robot_update};

pub type Path = robot_get::Path;
pub type Error = robot_update::Error;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::DELETE;

    type Head = Path;
    type Body = ();
    type Response = Result<NoContent, Error>;
}
