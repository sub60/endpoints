//! The `DELETE /accounts/{account_id}/billing/payment-methods/{payment_method_id}`
//! endpoint.
//!
//! Removes a payment method from an account.

use http::Method;
use sub60_endpoints_common::body::{Json, WithMessage};
use sub60_endpoints_common::response::{NoContent, WithStatusOf};
use sub60_endpoints_common::{PathParams, error, status};

use crate::{AccountId, PaymentMethodId};

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PathParams)]
#[route("/accounts/{account_id}/billing/payment-methods/{payment_method_id}")]
pub struct Path {
    pub account_id: AccountId,
    pub payment_method_id: PaymentMethodId,
}

#[derive(
    Debug,
    derive_more::Display,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    sub60_endpoints_common::Statuses,
)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum Error {
    Unauthorized(error::Unauthorized),
    Forbidden(error::Forbidden),
    /// The account or the payment method doesn't exist, or the caller can't
    /// see it.
    NotFound(error::NotFound),
    #[display(
        "removing the default payment method would leave the account without \
         a default"
    )]
    DefaultPaymentMethod(status::Conflict),
    #[display(
        "removing the payment method would leave the subscription with \
         nothing to charge"
    )]
    PaymentMethodInUse(status::Conflict),
    Internal(error::Internal),
}

impl sub60_endpoints_common::Endpoint for Endpoint {
    const METHOD: Method = Method::DELETE;

    type Path = Path;
    type Request = ();
    type Response = NoContent;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
