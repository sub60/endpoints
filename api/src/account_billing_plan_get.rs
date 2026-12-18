//! The `GET /accounts/{account_id}/billing/plan` endpoint.
//!
//! Gets an account's [plan](Response).

use http::{Method, StatusCode};
use sub60_endpoint::PathParams;
use sub60_endpoint::format::Json;
use sub60_types::{AccountId, BasePlan, PaidPlan, Terms};

pub type Error = crate::account_billing_get::Error;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PathParams)]
#[route("/accounts/{account_id}/billing/plan")]
pub struct Path {
    pub account_id: AccountId,
}

#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    sub60_endpoint::Body,
    sub60_endpoint::Status,
)]
#[body(Json)]
#[status(StatusCode::OK)]
#[schemars(rename = "AccountPlan")]
pub struct Response {
    pub plan: Plan,
    /// What the account's current plan includes and charges.
    pub terms: Terms,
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
#[serde(untagged)]
pub enum Plan {
    Base(BasePlan),
    Paid(PaidPlan),
}

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::GET;

    type Head = Path;
    type Body = ();
    type Response = Result<Response, Error>;
}
