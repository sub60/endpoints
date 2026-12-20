//! The `POST /identities` endpoint.
//!
//! Links a new way to sign in to a user.

use http::{Method, StatusCode};
use sub60_endpoint::format::{Json, JsonError};
use sub60_endpoint::{WithQuery, error};
use sub60_types::{Identity, UserId};

use crate::identity_list;

pub type Path = identity_list::Path;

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
    pub user_id: UserId,
}

#[derive(Debug, Clone, PartialEq, Eq, sub60_endpoint::Body)]
#[body(Json)]
pub struct Request(pub Proof);

/// The provider's proof that the caller owns the identity.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
#[serde(tag = "provider", rename_all = "snake_case")]
#[schemars(rename = "CreateIdentityRequest")]
pub enum Proof {
    #[serde(rename = "github")]
    GitHub {
        /// The `code` query parameter of GitHub's redirect.
        code: String,

        /// The
        /// [`code_verifier`](crate::auth_github_sign_in::Response::code_verifier)
        /// returned by the sign-in request that started the flow.
        code_verifier: String,
    },
}

#[derive(
    Debug, Clone, PartialEq, Eq, sub60_endpoint::Body, sub60_endpoint::Status,
)]
#[body(Json)]
pub enum Response {
    /// The identity is now linked to the user.
    #[status(StatusCode::CREATED)]
    Created(Identity),

    /// The identity was already linked to the user.
    #[status(StatusCode::OK)]
    AlreadyLinked(Identity),
}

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
    /// The provider refused the proof, e.g. because the code expired, was
    /// already used, or doesn't match the code verifier.
    #[display("the provider refused the proof")]
    #[body(JsonError)]
    #[status(StatusCode::BAD_REQUEST)]
    InvalidProof,
    /// The identity belongs to another user.
    #[display("the identity belongs to another user")]
    #[body(JsonError)]
    #[status(StatusCode::CONFLICT)]
    IdentityTaken,
    /// The provider couldn't be reached, or answered with an unexpected
    /// response.
    #[display("the request to the provider failed")]
    #[body(JsonError)]
    #[status(StatusCode::BAD_GATEWAY)]
    ProviderUnavailable,
    Internal(error::Internal),
}

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::POST;

    type Head = WithQuery<Path, Query>;
    type Body = Request;
    type Response = Result<Response, Error>;
}
