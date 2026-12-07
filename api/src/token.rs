use sub60_endpoints_common::{Permission, Timestamp, TokenId};

use crate::{Expiration, Principal};

/// A token acting as its user or robot, narrowed to its `permissions`.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
pub struct Token {
    pub id: TokenId,
    pub description: String,
    pub permissions: Vec<Permission>,
    pub created_by: Principal,
    pub created_at: Timestamp,
    pub expires_at: Expiration,
    /// A recent time the token authenticated a request, or `None` if it never
    /// has.
    pub recently_used_at: Option<Timestamp>,
}
