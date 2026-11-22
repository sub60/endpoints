use alloc::borrow::Cow;
use core::fmt;
use core::str::FromStr;

use sub60_endpoints_common::{
    AccountId,
    AnyResourceId,
    Permission,
    ResourceIdFromStrError,
    ResourceIdKind,
    ResourceIdKindMismatchError,
    RobotId,
    Timestamp,
    TokenId,
};

use crate::{Expiration, Principal};

/// A token acting as its account or robot, narrowed to its `permissions`.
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

/// The personal account or robot a token acts as.
#[derive(Copy, Clone, PartialEq, Eq, Hash)]
pub enum TokenOwner {
    Account(AccountId),
    Robot(RobotId),
}

impl fmt::Debug for TokenOwner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Account(id) => id.fmt(f),
            Self::Robot(id) => id.fmt(f),
        }
    }
}

impl fmt::Display for TokenOwner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Account(id) => id.fmt(f),
            Self::Robot(id) => id.fmt(f),
        }
    }
}

impl FromStr for TokenOwner {
    type Err = ResourceIdFromStrError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse::<AnyResourceId>()?
            .try_into()
            .map_err(|_| ResourceIdFromStrError)
    }
}

impl TryFrom<AnyResourceId> for TokenOwner {
    type Error = ResourceIdKindMismatchError;

    fn try_from(id: AnyResourceId) -> Result<Self, Self::Error> {
        match id.kind() {
            ResourceIdKind::Account => id.try_into().map(Self::Account),
            ResourceIdKind::Robot => id.try_into().map(Self::Robot),
            _ => Err(ResourceIdKindMismatchError),
        }
    }
}

impl serde::Serialize for TokenOwner {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> serde::Deserialize<'de> for TokenOwner {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Self, D::Error> {
        AnyResourceId::deserialize(deserializer)?
            .try_into()
            .map_err(serde::de::Error::custom)
    }
}

impl schemars::JsonSchema for TokenOwner {
    fn schema_name() -> Cow<'static, str> {
        "TokenOwner".into()
    }

    fn json_schema(
        generator: &mut schemars::SchemaGenerator,
    ) -> schemars::Schema {
        schemars::json_schema!({
            "anyOf": [
                generator.subschema_for::<AccountId>(),
                generator.subschema_for::<RobotId>(),
            ],
        })
    }
}
