use http::StatusCode;
use sub60_endpoints_common::{
    AccountId,
    CacheId,
    CacheName,
    Permission,
    PermissionPattern,
    Timestamp,
};
use url::Url;

/// A public key as written in `trusted-public-keys`.
pub type PublicKey = String;

#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
pub struct Cache {
    pub id: CacheId,
    pub parent_id: AccountId,
    pub name: CacheName,
    pub substituter_url: Url,
    /// The public half of the key the cache signs its NARInfos with.
    pub public_key: PublicKey,
    /// The public halves of the cache's previous keys, each still signing its
    /// NARInfos until the given timestamp.
    pub retiring_public_keys: Vec<(PublicKey, Timestamp)>,
    /// The public keys verifying the NARInfos signed before they were pushed,
    /// with the time each was added.
    pub client_public_keys: Vec<(PublicKey, Timestamp)>,
    pub priority: u32,
    pub store_dir: String,
    /// What anyone can do on the cache, with or without a token.
    pub public_permissions: Vec<Permission>,
    /// The permissions the request's principal has on the cache.
    pub my_permissions: Vec<PermissionPattern>,
    /// Whether the cache is private on a plan that doesn't include private
    /// caches.
    pub suspended: bool,
    pub created_at: Timestamp,
    /// The cache's usage, or `None` if the request's principal isn't a member
    /// of the cache's account.
    pub usage: Option<CacheUsage>,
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
pub struct CacheUsage {
    /// The total byte size of the cache's NARInfos and of the NARs they
    /// reference.
    pub bytes: u64,
    /// The part of `bytes` that no other cache of the account references, i.e.
    /// what deleting the cache would free.
    pub exclusive_bytes: u64,
    /// The number of store paths in the cache.
    pub path_count: u64,
    /// The time this usage was measured at.
    pub measured_at: Timestamp,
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

impl sub60_endpoints_common::response::Status for InvalidPublicPermissions {
    const STATUS: StatusCode = StatusCode::BAD_REQUEST;
}
