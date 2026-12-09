//! The `GET /accounts/{account_id}/billing/subscription` endpoint.
//!
//! Gets an account's [`Subscription`].

use core::ops::Range;

use http::Method;
use sub60_types::body::{Json, WithMessage};
use sub60_types::response::{Ok, WithStatusOf};
use sub60_types::{
    AccountId,
    Money,
    PaidPlan,
    PathParams,
    Timestamp,
    error,
    status,
};

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PathParams)]
#[route("/accounts/{account_id}/billing/subscription")]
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
)]
pub struct Subscription {
    pub plan: PaidPlan,
    pub price: Money,
    /// The price of a GiB-month of cache storage beyond the plan's included
    /// amount, or `None` if the subscription doesn't allow overages.
    pub storage_overage_price: Option<Money>,
    pub current_period: Range<Timestamp>,
    pub max_overage_bytes: u64,
    /// The plan the subscription renews to at the end of the current period, or
    /// `None` if the subscription ends with the current period, after which the
    /// account is back on the base plan. This differs from
    /// [plan](`Subscription::plan`) when downgrading to a less expensive paid
    /// plan.
    pub next_plan: Option<PaidPlan>,
}

#[derive(
    Debug,
    derive_more::Display,
    derive_more::From,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    sub60_types::Statuses,
)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum Error {
    Unauthorized(error::Unauthorized),
    Forbidden(error::Forbidden),
    NotFound(error::NotFound),
    /// The account is on its base plan, without a subscription.
    #[display("the account has no subscription")]
    #[from(skip)]
    NoSubscription(status::Conflict),
    Internal(error::Internal),
}

impl sub60_types::Endpoint for Endpoint {
    const METHOD: Method = Method::GET;

    type Head = Path;
    type Body = ();
    type Response = Ok<Json<Subscription>>;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
