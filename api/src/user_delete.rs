//! The `DELETE /users/{user_id}` endpoint.
//!
//! Deletes a user and their identities, sessions and tokens.

use http::{Method, StatusCode};
use sub60_endpoint::format::JsonError;
use sub60_endpoint::{NoContent, error};
use sub60_types::{AccountId, BillingId};

use crate::user_get;

pub type Path = user_get::Path;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(
    Debug,
    derive_more::Display,
    derive_more::From,
    sub60_endpoint::Body,
    sub60_endpoint::Status,
)]
pub enum Error {
    Unauthorized(error::Unauthorized),
    Forbidden(error::Forbidden),
    NotFound(error::NotFound),
    LastOwner(SoleOwnership),
    Internal(error::Internal),
}

#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    derive_more::Display,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    sub60_endpoint::Body,
    sub60_endpoint::Status,
)]
#[body(JsonError, name = "last_owner")]
#[display(
    "deleting the user would leave accounts or billing profiles without an \
     owner"
)]
#[status(StatusCode::CONFLICT)]
pub struct SoleOwnership {
    pub accounts: Vec<AccountId>,
    pub billing_profiles: Vec<BillingId>,
}

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::DELETE;

    type Head = Path;
    type Body = ();
    type Response = Result<NoContent, Error>;
}
