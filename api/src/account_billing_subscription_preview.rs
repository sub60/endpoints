//! The `GET /accounts/{account_id}/billing/subscription/preview` endpoint.
//!
//! Previews how much it would cost to subscribe an account to a paid plan or to
//! upgrade its subscription to a more expensive one.

use http::Method;
use sub60_endpoints_common::body::{Json, WithMessage};
use sub60_endpoints_common::request::WithQuery;
use sub60_endpoints_common::response::{Ok, WithStatusOf};
use sub60_endpoints_common::{AccountId, PathParams, error, status};

use crate::{Money, PaidPlan};

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PathParams)]
#[route("/accounts/{account_id}/billing/subscription/preview")]
pub struct Path {
    pub account_id: AccountId,
}

#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
pub struct Query {
    pub plan: PaidPlan,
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
#[schemars(rename = "SubscriptionPreview")]
pub struct Response {
    /// The amount charged right away. A first subscription charges the plan's
    /// full price, and an upgrade the price difference for the rest of the
    /// current period.
    pub charge: Money,
}

#[derive(
    Debug,
    derive_more::Display,
    derive_more::From,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    sub60_endpoints_common::Statuses,
)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum Error {
    Unauthorized(error::Unauthorized),
    Forbidden(error::Forbidden),
    NotFound(error::NotFound),
    /// The plan is set by hand, and accounts can't switch to it themselves.
    #[display("the plan isn't self-serve")]
    #[from(skip)]
    NotSelfServe(status::BadRequest),
    /// The plan doesn't cost more than the account's current subscription.
    #[display("the plan isn't an upgrade")]
    #[from(skip)]
    NotAnUpgrade(status::BadRequest),
    /// The account has overdue invoices that have to be paid before its plan
    /// can change.
    #[display("the account has overdue invoices")]
    #[from(skip)]
    PastDue(status::Conflict),
    Internal(error::Internal),
}

impl sub60_endpoints_common::Endpoint for Endpoint {
    const METHOD: Method = Method::GET;

    type Head = WithQuery<Path, Query>;
    type Body = ();
    type Response = Ok<Json<Response>>;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
