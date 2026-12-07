use core::fmt;
use core::str::FromStr;

use crate::AnyResourceId;

#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    Hash,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
pub struct Permission {
    /// The action, or `None` for any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<Action>,
    /// The resource, or `None` for any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resource: Option<Resource>,
    /// The resource whose subtree the permission is limited to, or `None` for
    /// any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub within: Option<AnyResourceId>,
}

#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    Hash,
    schemars::JsonSchema,
    serde_with::SerializeDisplay,
    serde_with::DeserializeFromStr,
)]
#[schemars(rename_all = "snake_case")]
pub enum Action {
    Create,
    Read,
    /// Lets a request find the resource by enumerating or searching, without
    /// knowing its ID.
    List,
    Update,
    Delete,
}

#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    Hash,
    schemars::JsonSchema,
    serde_with::SerializeDisplay,
    serde_with::DeserializeFromStr,
)]
#[schemars(rename_all = "snake_case")]
pub enum Resource {
    Access,
    Account,
    Anyone,
    Billing,
    Cache,
    CiBinding,
    Identity,
    Invoice,
    PaymentMethod,
    Robot,
    Session,
    StorePath,
    Token,
    User,
}

/// The error returned when parsing text that isn't an [`Action`]'s name.
#[derive(Debug, Copy, Clone, PartialEq, Eq, derive_more::Display)]
#[display("unknown action")]
pub struct ActionFromStrError;

/// The error returned when parsing text that isn't a [`Resource`]'s name.
#[derive(Debug, Copy, Clone, PartialEq, Eq, derive_more::Display)]
#[display("unknown resource")]
pub struct ResourceFromStrError;

impl Action {
    const ALL: [Self; 5] =
        [Self::Create, Self::Read, Self::List, Self::Update, Self::Delete];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Create => "create",
            Self::Read => "read",
            Self::List => "list",
            Self::Update => "update",
            Self::Delete => "delete",
        }
    }
}

impl Resource {
    const ALL: [Self; 14] = [
        Self::Access,
        Self::Account,
        Self::Anyone,
        Self::Billing,
        Self::Cache,
        Self::CiBinding,
        Self::Identity,
        Self::Invoice,
        Self::PaymentMethod,
        Self::Robot,
        Self::Session,
        Self::StorePath,
        Self::Token,
        Self::User,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Access => "access",
            Self::Account => "account",
            Self::Anyone => "anyone",
            Self::Billing => "billing",
            Self::Cache => "cache",
            Self::CiBinding => "ci_binding",
            Self::Identity => "identity",
            Self::Invoice => "invoice",
            Self::PaymentMethod => "payment_method",
            Self::Robot => "robot",
            Self::Session => "session",
            Self::StorePath => "store_path",
            Self::Token => "token",
            Self::User => "user",
        }
    }
}

impl fmt::Display for Action {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl fmt::Display for Resource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Action {
    type Err = ActionFromStrError;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|action| action.as_str() == name)
            .ok_or(ActionFromStrError)
    }
}

impl FromStr for Resource {
    type Err = ResourceFromStrError;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|resource| resource.as_str() == name)
            .ok_or(ResourceFromStrError)
    }
}

impl core::error::Error for ActionFromStrError {}

impl core::error::Error for ResourceFromStrError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip() {
        for action in Action::ALL {
            let name = action.as_str();
            assert_eq!(name.parse(), Ok(action));
            assert_eq!(serde_json::to_value(action).unwrap(), name);
            assert_eq!(
                serde_json::from_value::<Action>(name.into()).unwrap(),
                action
            );
        }

        for resource in Resource::ALL {
            let name = resource.as_str();
            assert_eq!(name.parse(), Ok(resource));
            assert_eq!(serde_json::to_value(resource).unwrap(), name);
            assert_eq!(
                serde_json::from_value::<Resource>(name.into()).unwrap(),
                resource
            );
        }
    }
}
