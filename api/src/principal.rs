use alloc::borrow::Cow;
use core::fmt;
use core::str::FromStr;

use sub60_endpoints_common::{
    AccountId,
    AnyResourceId,
    AnyoneId,
    CiBindingId,
    ResourceIdFromStrError,
    ResourceIdKind,
    ResourceIdKindMismatchError,
    RobotId,
    SessionId,
    TokenId,
    UserId,
};

#[derive(Copy, Clone, PartialEq, Eq, Hash)]
pub enum Principal {
    User(UserId),
    Account(AccountId),
    Robot(RobotId),
    Anyone(AnyoneId),
    Session(SessionId),
    Token(TokenId),
    CiBinding(CiBindingId),
}

impl fmt::Debug for Principal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::User(id) => id.fmt(f),
            Self::Account(id) => id.fmt(f),
            Self::Robot(id) => id.fmt(f),
            Self::Anyone(id) => id.fmt(f),
            Self::Session(id) => id.fmt(f),
            Self::Token(id) => id.fmt(f),
            Self::CiBinding(id) => id.fmt(f),
        }
    }
}

impl fmt::Display for Principal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::User(id) => id.fmt(f),
            Self::Account(id) => id.fmt(f),
            Self::Robot(id) => id.fmt(f),
            Self::Anyone(id) => id.fmt(f),
            Self::Session(id) => id.fmt(f),
            Self::Token(id) => id.fmt(f),
            Self::CiBinding(id) => id.fmt(f),
        }
    }
}

impl FromStr for Principal {
    type Err = ResourceIdFromStrError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse::<AnyResourceId>()?
            .try_into()
            .map_err(|_| ResourceIdFromStrError)
    }
}

impl TryFrom<AnyResourceId> for Principal {
    type Error = ResourceIdKindMismatchError;

    fn try_from(id: AnyResourceId) -> Result<Self, Self::Error> {
        match id.kind() {
            ResourceIdKind::User => id.try_into().map(Self::User),
            ResourceIdKind::Account => id.try_into().map(Self::Account),
            ResourceIdKind::Robot => id.try_into().map(Self::Robot),
            ResourceIdKind::Anyone => id.try_into().map(Self::Anyone),
            ResourceIdKind::Session => id.try_into().map(Self::Session),
            ResourceIdKind::Token => id.try_into().map(Self::Token),
            ResourceIdKind::CiBinding => id.try_into().map(Self::CiBinding),
            _ => Err(ResourceIdKindMismatchError),
        }
    }
}

impl serde::Serialize for Principal {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> serde::Deserialize<'de> for Principal {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Self, D::Error> {
        AnyResourceId::deserialize(deserializer)?
            .try_into()
            .map_err(serde::de::Error::custom)
    }
}

impl schemars::JsonSchema for Principal {
    fn schema_name() -> Cow<'static, str> {
        "Principal".into()
    }

    fn json_schema(
        generator: &mut schemars::SchemaGenerator,
    ) -> schemars::Schema {
        schemars::json_schema!({
            "anyOf": [
                generator.subschema_for::<UserId>(),
                generator.subschema_for::<AccountId>(),
                generator.subschema_for::<RobotId>(),
                generator.subschema_for::<AnyoneId>(),
                generator.subschema_for::<SessionId>(),
                generator.subschema_for::<TokenId>(),
                generator.subschema_for::<CiBindingId>(),
            ],
        })
    }
}
