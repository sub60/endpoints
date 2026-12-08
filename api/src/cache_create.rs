//! The `POST /caches` endpoint.
//!
//! Creates a cache.

use http::Method;
use sub60_endpoints_common::body::{Json, WithMessage};
use sub60_endpoints_common::request::WithQuery;
use sub60_endpoints_common::response::{Created, WithStatusOf};
use sub60_endpoints_common::{
    AccountId,
    BoundedVec,
    CacheName,
    PermissionPattern,
    error,
    status,
};

use crate::{Cache, InvalidPublicPermissions, MAX_PERMISSIONS, cache_list};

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
    pub public_permissions: BoundedVec<PermissionPattern, MAX_PERMISSIONS>,
}

#[derive(
    Debug,
    derive_more::Display,
    derive_more::From,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    sub60_endpoints_common::Statuses,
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

impl sub60_endpoints_common::Endpoint for Endpoint {
    const METHOD: Method = Method::POST;

    type Head = WithQuery<Path, Query>;
    type Body = Json<Request>;
    type Response = Created<Json<Cache>>;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
