use sub60_endpoints_common::{CiBindingId, Permission, Timestamp};

use crate::Principal;

/// A way for CI jobs to authenticate as a robot.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
pub struct CiBinding {
    pub id: CiBindingId,
    pub jobs: CiJobs,
    pub permissions: Vec<Permission>,
    pub created_by: Principal,
    pub created_at: Timestamp,
}

#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
#[serde(tag = "host", rename_all = "snake_case")]
pub enum CiJobs {
    GithubActions {
        owner_id: u64,
        /// `None` matches all of the owner's repos.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        repository_id: Option<u64>,
        /// The Git ref (e.g. `refs/heads/main`) or `None` to match any ref.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        r#ref: Option<String>,
    },
}
