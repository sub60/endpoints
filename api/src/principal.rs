use core::fmt;
use core::str::FromStr;

use sub60_endpoints_common::{
    AccountId,
    AnyResourceId,
    AnyoneId,
    CiJobId,
    Resource,
    ResourceIdFromStrError,
    ResourceIdKindMismatchError,
    RobotId,
    SessionId,
    TokenId,
    UserId,
};

#[derive(
    Copy,
    Clone,
    PartialEq,
    Eq,
    Hash,
    schemars::JsonSchema,
    serde_with::SerializeDisplay,
    serde_with::DeserializeFromStr,
)]
#[schemars(untagged)]
pub enum Principal {
    User(UserId),
    Account(AccountId),
    Robot(RobotId),
    Anyone(AnyoneId),
    Session(SessionId),
    Token(TokenId),
    CiJob(CiJobId),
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
            Self::CiJob(id) => id.fmt(f),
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
            Self::CiJob(id) => id.fmt(f),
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

impl From<Principal> for AnyResourceId {
    fn from(principal: Principal) -> Self {
        match principal {
            Principal::User(id) => id.into(),
            Principal::Account(id) => id.into(),
            Principal::Robot(id) => id.into(),
            Principal::Anyone(id) => id.into(),
            Principal::Session(id) => id.into(),
            Principal::Token(id) => id.into(),
            Principal::CiJob(id) => id.into(),
        }
    }
}

impl TryFrom<AnyResourceId> for Principal {
    type Error = ResourceIdKindMismatchError;

    fn try_from(id: AnyResourceId) -> Result<Self, Self::Error> {
        match id.kind() {
            Resource::User => id.try_into().map(Self::User),
            Resource::Account => id.try_into().map(Self::Account),
            Resource::Robot => id.try_into().map(Self::Robot),
            Resource::Anyone => id.try_into().map(Self::Anyone),
            Resource::Session => id.try_into().map(Self::Session),
            Resource::Token => id.try_into().map(Self::Token),
            Resource::CiJob => id.try_into().map(Self::CiJob),
            _ => Err(ResourceIdKindMismatchError),
        }
    }
}
