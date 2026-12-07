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
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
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
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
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
    RobotToken,
    Session,
    StorePath,
    User,
    UserToken,
}
