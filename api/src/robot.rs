use sub60_endpoints_common::{RobotId, Timestamp};

use crate::Principal;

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
