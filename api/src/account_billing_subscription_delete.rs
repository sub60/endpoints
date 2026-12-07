//! The `DELETE /accounts/{account_id}/billing/subscription` endpoint.
//!
//! Ends an account's [`Subscription`] after the end of the current billing
//! cycle.

use http::Method;
use sub60_endpoints_common::body::{Json, WithMessage};
use sub60_endpoints_common::response::{Ok, WithStatusOf};

use crate::Subscription;

pub type Path = crate::account_billing_subscription_get::Path;
pub type Error = crate::account_billing_subscription_get::Error;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

impl sub60_endpoints_common::Endpoint for Endpoint {
    const METHOD: Method = Method::DELETE;

    type Path = Path;
    type Request = ();
    type Response = Ok<Json<Subscription>>;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
