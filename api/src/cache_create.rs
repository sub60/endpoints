//! The `POST /caches` endpoint.
//!
//! Creates a cache.

use http::{Method, StatusCode};
use sub60_types::body::{Json, WithMessage};
use sub60_types::request::WithQuery;
use sub60_types::response::{Created, WithStatusOf};
use sub60_types::{
    AccountId,
    BoundedVec,
    Cache,
    CacheName,
    PermissionPattern,
    Unique,
    error,
    status,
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
)]
#[schemars(rename = "CreateCacheRequest")]
pub struct Request {
    pub name: CacheName,
    pub priority: u32,
    /// What anyone can do on the cache, with or without a token.
    pub public_permissions:
        Unique<BoundedVec<PermissionPattern, MAX_PERMISSIONS>>,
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
    /// The account doesn't exist, or the caller can't see it.
    NotFound(error::NotFound),
    InvalidPublicPermissions(InvalidPublicPermissions),
    #[display("the account's plan doesn't include private caches")]
    #[from(skip)]
    PrivateCachesNotInPlan(status::Forbidden),
    /// The account already has a cache with the name, ignoring case.
    #[display("the account already has a cache with that name")]
    #[from(skip)]
    NameTaken(status::Conflict),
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
)]
#[display("public permissions can only read and list, and can't have a within")]
pub struct InvalidPublicPermissions {
    pub invalid: Vec<PermissionPattern>,
}

impl sub60_types::Endpoint for Endpoint {
    const METHOD: Method = Method::POST;

    type Head = WithQuery<Path, Query>;
    type Body = Json<Request>;
    type Response = Created<Json<Cache>>;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}

impl sub60_types::response::Status for InvalidPublicPermissions {
    const STATUS: StatusCode = StatusCode::BAD_REQUEST;
}
