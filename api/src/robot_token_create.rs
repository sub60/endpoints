//! The `POST /robots/{robot_id}/tokens` endpoint.
//!
//! Creates a token for a robot.

use http::Method;
use sub60_endpoints_common::body::{Json, WithMessage};
use sub60_endpoints_common::response::{Created, WithStatusOf};

use crate::{robot_token_list, user_token_create};

pub type Path = robot_token_list::Path;
pub type Request = user_token_create::Request;
pub type Response = user_token_create::Response;
pub type Error = user_token_create::Error;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

impl sub60_endpoints_common::Endpoint for Endpoint {
    const METHOD: Method = Method::POST;

    type Path = Path;
    type Request = Json<Request>;
    type Response = Created<Json<Response>>;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
