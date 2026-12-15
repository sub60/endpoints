//! The `GET /access` endpoint.
//!
//! Lists who has access to a resource, or what a principal has access to,
//! newest first.

use core::num::NonZeroU16;

use http::Method;
use sub60_types::body::{Json, WithMessage};
use sub60_types::request::WithQuery;
use sub60_types::response::{Ok, WithStatusOf};
use sub60_types::{
    Access,
    AnyResourceId,
    Cursor,
    PathParams,
    Principal,
    error,
};

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PathParams)]
#[route("/access")]
pub struct Path;

#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
pub struct Query {
    #[serde(flatten)]
    pub filter: Filter,
    pub limit: NonZeroU16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<Cursor>,
}

#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
#[serde(untagged)]
pub enum Filter {
    /// The principal's access to the resource.
    Both { resource: AnyResourceId, principal: Principal },
    /// Who has access to the resource.
    Resource { resource: AnyResourceId },
    /// What the principal has access to.
    Principal { principal: Principal },
}

#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
#[schemars(rename = "AccessList")]
pub struct Response {
    pub access: Vec<Access>,
    pub next_cursor: Option<Cursor>,
}

#[derive(
    Debug,
    derive_more::Display,
    derive_more::From,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    sub60_types::Statuses,
)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum Error {
    Unauthorized(error::Unauthorized),
    Forbidden(error::Forbidden),
    /// The resource or the principal doesn't exist, or the caller has no access
    /// to it.
    NotFound(error::NotFound),
    InvalidCursor(error::InvalidCursor),
    Internal(error::Internal),
}

impl sub60_types::Endpoint for Endpoint {
    const METHOD: Method = Method::GET;

    type Head = WithQuery<Path, Query>;
    type Body = ();
    type Response = Ok<Json<Response>>;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
