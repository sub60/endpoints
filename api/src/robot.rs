use sub60_endpoints_common::{RobotId, RobotTokenId, Timestamp};

use crate::{Expiration, Principal};

#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
pub struct Robot {
    pub id: RobotId,
    pub description: String,
    pub created_by: Principal,
    pub created_at: Timestamp,
}

/// A token authenticating as a robot.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
pub struct RobotToken {
    pub id: RobotTokenId,
    pub description: String,
    pub created_by: Principal,
    pub created_at: Timestamp,
    pub expires_at: Expiration,
    pub recently_used_at: Option<Timestamp>,
}
