//! The `DELETE /accounts/{account_id}/billing/subscription` endpoint.
//!
//! Ends an account's [`Subscription`] after the end of the current billing
//! cycle.

use http::{Method, StatusCode};
use sub60_endpoint::format::Json;

use crate::account_billing_subscription_get::Subscription;

pub type Path = crate::account_billing_subscription_get::Path;
pub type Error = crate::account_billing_subscription_get::Error;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(
    Debug, Clone, PartialEq, Eq, sub60_endpoint::Body, sub60_endpoint::Status,
)]
#[body(Json)]
#[status(StatusCode::OK)]
pub struct Response(pub Subscription);

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::DELETE;

    type Head = Path;
    type Body = ();
    type Response = Result<Response, Error>;
}
