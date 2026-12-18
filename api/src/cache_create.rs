//! The `POST /caches` endpoint.
//!
//! Creates a cache.

use http::{Method, StatusCode};
use sub60_endpoint::format::{Json, JsonError};
use sub60_endpoint::{WithQuery, error};
use sub60_types::{
    AccountId,
    BoundedVec,
    Cache,
    CacheName,
    PermissionPattern,
    Unique,
};

use crate::{MAX_PERMISSIONS, cache_list};

pub type Path = cache_list::Path;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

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
pub struct Query {
    pub account_id: AccountId,
}

#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    sub60_endpoint::Body,
)]
#[body(Json)]
#[schemars(rename = "CreateCacheRequest")]
pub struct Request {
    pub name: CacheName,
    pub priority: u32,
    /// What anyone can do on the cache, with or without a token.
    pub public_permissions:
        Unique<BoundedVec<PermissionPattern, MAX_PERMISSIONS>>,
}

#[derive(
    Debug, Clone, PartialEq, Eq, sub60_endpoint::Body, sub60_endpoint::Status,
)]
#[body(Json)]
#[status(StatusCode::CREATED)]
pub struct Response(pub Cache);

#[derive(
    Debug,
    derive_more::Display,
    derive_more::From,
    sub60_endpoint::Body,
    sub60_endpoint::Status,
)]
pub enum Error {
    Unauthorized(error::Unauthorized),
    Forbidden(error::Forbidden),
    /// The account doesn't exist, or the caller can't see it.
    NotFound(error::NotFound),
    InvalidPublicPermissions(InvalidPublicPermissions),
    #[display("the account's plan doesn't include private caches")]
    #[body(JsonError)]
    #[status(StatusCode::FORBIDDEN)]
    PrivateCachesNotInPlan,
    /// The account already has a cache with the name, ignoring case.
    #[display("the account already has a cache with that name")]
    #[body(JsonError)]
    #[status(StatusCode::CONFLICT)]
    NameTaken,
    Internal(error::Internal),
}

/// A cache request's `public_permissions` lists permissions whose action isn't
/// `read` or `list`, or that have a `within`.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    derive_more::Display,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    sub60_endpoint::Body,
    sub60_endpoint::Status,
)]
#[body(JsonError)]
#[display("public permissions can only read and list, and can't have a within")]
#[status(StatusCode::BAD_REQUEST)]
pub struct InvalidPublicPermissions {
    pub invalid: Vec<PermissionPattern>,
}

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::POST;

    type Head = WithQuery<Path, Query>;
    type Body = Request;
    type Response = Result<Response, Error>;
}
