//! The `POST /identities` endpoint.
//!
//! Links a new way to log in to a user.

use http::Method;
use sub60_types::body::{Json, WithMessage};
use sub60_types::request::WithQuery;
use sub60_types::response::{Created, Ok, WithStatusOf};
use sub60_types::{Identity, UserId, error, status};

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
pub enum Request {
    #[serde(rename = "github")]
    GitHub {
        /// The `code` query parameter of GitHub's redirect.
        code: String,

        /// The
        /// [`code_verifier`](crate::auth_github_login::Response::code_verifier)
        /// returned by the login request that started the flow.
        code_verifier: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, sub60_types::Alternatives)]
pub enum Response {
    /// The identity is now linked to the user.
    Created(Created<Json<Identity>>),

    /// The identity was already linked to the user.
    AlreadyLinked(Ok<Json<Identity>>),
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
    /// The provider refused the proof, e.g. because the code expired, was
    /// already used, or doesn't match the code verifier.
    #[display("the provider refused the proof")]
    #[from(skip)]
    InvalidProof(status::BadRequest),
    /// The identity belongs to another user.
    #[display("the identity belongs to another user")]
    #[from(skip)]
    IdentityTaken(status::Conflict),
    /// The provider couldn't be reached, or answered with an unexpected
    /// response.
    #[display("the request to the provider failed")]
    #[from(skip)]
    ProviderUnavailable(status::BadGateway),
    Internal(error::Internal),
}

impl sub60_types::Endpoint for Endpoint {
    const METHOD: Method = Method::POST;

    type Head = WithQuery<Path, Query>;
    type Body = Json<Request>;
    type Response = Response;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
