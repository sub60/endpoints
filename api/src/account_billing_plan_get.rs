//! The `GET /accounts/{account_id}/billing/plan` endpoint.
//!
//! Gets an account's [`AccountPlan`].

use http::Method;
use sub60_endpoints_common::body::{Json, WithMessage};
use sub60_endpoints_common::response::{Ok, WithStatusOf};
use sub60_endpoints_common::{AccountId, PathParams};

use crate::AccountPlan;

pub type Error = crate::account_billing_get::Error;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PathParams)]
#[route("/accounts/{account_id}/billing/plan")]
pub struct Path {
    pub account_id: AccountId,
}

impl sub60_endpoints_common::Endpoint for Endpoint {
    const METHOD: Method = Method::GET;

    type Path = Path;
    type Request = ();
    type Response = Ok<Json<AccountPlan>>;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
