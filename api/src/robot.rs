use sub60_endpoints_common::{AccountId, RobotId, Timestamp};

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
    pub parent_id: AccountId,
    pub description: String,
    pub created_by: Principal,
    pub created_at: Timestamp,
}
