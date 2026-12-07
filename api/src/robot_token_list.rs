//! The `GET /robots/{robot_id}/tokens` endpoint.
//!
//! Lists a robot's tokens, newest first.

use http::Method;
use sub60_endpoints_common::body::{Json, WithMessage};
use sub60_endpoints_common::request::WithQuery;
use sub60_endpoints_common::response::{Ok, WithStatusOf};
use sub60_endpoints_common::{PathParams, RobotId};

use crate::user_token_list;

pub type Query = user_token_list::Query;
pub type Response = user_token_list::Response;
pub type Error = user_token_list::Error;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PathParams)]
#[route("/robots/{robot_id}/tokens")]
pub struct Path {
    pub robot_id: RobotId,
}

impl sub60_endpoints_common::Endpoint for Endpoint {
    const METHOD: Method = Method::GET;

    type Path = Path;
    type Request = WithQuery<Query>;
    type Response = Ok<Json<Response>>;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
