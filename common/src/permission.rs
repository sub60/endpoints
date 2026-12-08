use core::fmt;
use core::str::FromStr;

use crate::{AnyResourceId, Resource};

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
    pub action: Action,
    pub resource: Resource,
    /// The resource whose subtree the permission is limited to.
    pub within: AnyResourceId,
}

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
#[serde(from = "PermissionPatternRepr", into = "PermissionPatternRepr")]
pub struct PermissionPattern {
    /// The action, or `None` for any.
    pub action: Option<Action>,
    /// The resource, or `None` for any.
    pub resource: Option<Resource>,
    /// The resource whose subtree the pattern is limited to, or `None` for
    /// any.
    pub within: Option<AnyResourceId>,
}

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
pub struct Blocked {
    /// The action, or `None` for any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<Action>,
    /// The resource, or `None` for any (except [`Access`](Resource::Access)).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resource: Option<Resource>,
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

#[derive(serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(untagged)]
enum PermissionPatternRepr {
    All(All),
    Narrowed {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        action: Option<Action>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        resource: Option<Resource>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        within: Option<AnyResourceId>,
    },
}

#[derive(serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline)]
enum All {
    All,
}

/// The error returned when parsing text that isn't an [`Action`]'s name.
#[derive(Debug, Copy, Clone, PartialEq, Eq, derive_more::Display)]
#[display("unknown action")]
pub struct ActionFromStrError;

impl PermissionPattern {
    /// Every action on every resource.
    pub const ALL: Self = Self { action: None, resource: None, within: None };

    #[must_use]
    pub const fn action(self, action: Action) -> Self {
        Self { action: Some(action), ..self }
    }

    #[must_use]
    pub const fn resource(self, resource: Resource) -> Self {
        Self { resource: Some(resource), ..self }
    }

    #[must_use]
    pub fn within(self, within: impl Into<AnyResourceId>) -> Self {
        Self { within: Some(within.into()), ..self }
    }
}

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

impl fmt::Display for Action {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<Permission> for PermissionPattern {
    fn from(permission: Permission) -> Self {
        let Permission { action, resource, within } = permission;

        Self {
            action: Some(action),
            resource: Some(resource),
            within: Some(within),
        }
    }
}

impl From<PermissionPattern> for PermissionPatternRepr {
    fn from(pattern: PermissionPattern) -> Self {
        if pattern == PermissionPattern::ALL {
            return Self::All(All::All);
        }

        let PermissionPattern { action, resource, within } = pattern;
        Self::Narrowed { action, resource, within }
    }
}

impl From<PermissionPatternRepr> for PermissionPattern {
    fn from(repr: PermissionPatternRepr) -> Self {
        match repr {
            PermissionPatternRepr::All(All::All) => Self::ALL,
            PermissionPatternRepr::Narrowed { action, resource, within } => {
                Self { action, resource, within }
            },
        }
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

impl core::error::Error for ActionFromStrError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn permission_pattern_all_serde_round_trip() {
        assert_eq!(
            serde_json::to_value(PermissionPattern::ALL).unwrap(),
            "all"
        );

        for json in [serde_json::json!("all"), serde_json::json!({})] {
            assert_eq!(
                serde_json::from_value::<PermissionPattern>(json).unwrap(),
                PermissionPattern::ALL,
            );
        }
    }

    #[test]
    fn action_names_round_trip() {
        for action in Action::ALL {
            let name = action.as_str();
            assert_eq!(name.parse(), Ok(action));
            assert_eq!(serde_json::to_value(action).unwrap(), name);
            assert_eq!(
                serde_json::from_value::<Action>(name.into()).unwrap(),
                action
            );
        }
    }
}
