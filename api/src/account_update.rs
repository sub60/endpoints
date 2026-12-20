//! The `PATCH /accounts/{account_id}` endpoint.
//!
//! Changes which billing profile pays for an account. The caller needs
//! permission to update both the account and the new billing profile.

use http::{Method, StatusCode};
use sub60_endpoint::WithQuery;
use sub60_endpoint::format::Json;
use sub60_types::{Account, BillingId};

pub type Path = crate::account_get::Path;
pub type Error = crate::account_delete::Error;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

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
    pub billed_to: BillingId,
}

#[derive(
    Debug, Clone, PartialEq, Eq, sub60_endpoint::Body, sub60_endpoint::Status,
)]
#[body(Json)]
#[status(StatusCode::OK)]
pub struct Response(pub Account);

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::PATCH;

    type Head = WithQuery<Path, Query>;
    type Body = ();
    type Response = Result<Response, Error>;
}
