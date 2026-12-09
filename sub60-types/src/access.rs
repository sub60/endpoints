use crate::{
    Action,
    AnyResourceId,
    PermissionPattern,
    Principal,
    Resource,
    ResourceKind,
    Timestamp,
};

/// A principal's access to a resource.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
pub struct Access {
    pub parent_id: AnyResourceId,
    pub principal: Principal,
    pub permissions: Vec<PermissionPattern>,
    pub blocked: Vec<Blocked>,
    pub created_by: Principal,
    pub created_at: Timestamp,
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
    /// The resource, or `None` for any (except [`Access`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resource: Option<ResourceKind>,
}

impl Resource for Access {
    const KIND: ResourceKind = ResourceKind::Access;
}
