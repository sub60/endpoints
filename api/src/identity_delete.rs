//! The `DELETE /identities/{identity_id}` endpoint.
//!
//! Unlinks an identity and revokes the sessions created through it.

use http::{Method, StatusCode};
use sub60_endpoint::format::JsonError;
use sub60_endpoint::{NoContent, error};

use crate::identity_get;

pub type Path = identity_get::Path;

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
    #[display("the identity is the user's only way to sign in")]
    #[body(JsonError)]
    #[status(StatusCode::CONFLICT)]
    LastIdentity,
    Internal(error::Internal),
}

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::DELETE;

    type Head = Path;
    type Body = ();
    type Response = Result<NoContent, Error>;
}
