use sub60_endpoints_common::{Permission, Timestamp, UserTokenId};

use crate::Expiration;

/// A token acting as its user, narrowed to its `permissions`.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
pub struct UserToken {
    pub id: UserTokenId,
    pub description: String,
    /// The permissions of its user that the token can use.
    pub permissions: Vec<Permission>,
    pub created_at: Timestamp,
    pub expires_at: Expiration,
    /// A recent time the token authenticated a request, or `None` if it never
    /// has.
    pub recently_used_at: Option<Timestamp>,
}
