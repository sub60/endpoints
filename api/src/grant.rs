use http::StatusCode;
use sub60_endpoints_common::{
    AccountId,
    CacheId,
    GrantId,
    Permissions,
    RobotId,
    Timestamp,
};

/// A principal's permissions on an account or a cache.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
pub struct Grant {
    pub id: GrantId,
    pub principal: Principal,
    pub target: Target,
    pub permissions: Permissions,
    pub created_by: Principal,
    pub created_at: Timestamp,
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
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Principal {
    User { id: AccountId },
    Robot { id: RobotId },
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
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Target {
    Account { id: AccountId },
    Cache { id: CacheId },
}

/// A grant on a cache lists permissions that only exist on accounts.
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
#[display(
    "the grant is on a cache, but some of its permissions only exist on \
     accounts"
)]
pub struct InvalidGrantPermissions {
    pub invalid: Permissions,
}

/// The grant a principal already has on a target.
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
pub struct ExistingGrant {
    pub grant_id: GrantId,
}

impl sub60_endpoints_common::response::Status for ExistingGrant {
    const STATUS: StatusCode = StatusCode::CONFLICT;
}

impl sub60_endpoints_common::response::Status for InvalidGrantPermissions {
    const STATUS: StatusCode = StatusCode::BAD_REQUEST;
}
