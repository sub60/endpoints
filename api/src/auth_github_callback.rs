//! The `POST /auth/github/callback` endpoint.
//!
//! This endpoint is used to finish logging in with GitHub, once GitHub has
//! redirected the browser back with a `code`.

use http::Method;
use sub60_endpoints_common::body::{Json, WithMessage};
use sub60_endpoints_common::response::{Ok, WithStatusOf};
use sub60_endpoints_common::{
    EmailAddress,
    PathParams,
    SessionId,
    Timestamp,
    UserId,
    error,
    status,
};

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PathParams)]
#[route("/auth/github/callback")]
pub struct Path;

#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
#[schemars(rename = "GitHubCallbackRequest")]
pub struct Request {
    /// The `code` query parameter of GitHub's redirect.
    pub code: String,

    /// The [`code_verifier`](crate::auth_github_login::Response::code_verifier)
    /// returned by the login request that started the login.
    pub code_verifier: String,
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
#[schemars(rename = "GitHubCallbackResponse")]
pub struct Response {
    /// The ID of the user who logged in.
    pub user_id: UserId,

    /// The ID of the session the login started.
    pub session_id: SessionId,

    /// The token the client will use to authenticate the user's requests.
    pub token: String,

    /// The time the token stops being valid.
    pub expires_at: Timestamp,

    /// What the login did.
    pub outcome: LoginOutcome,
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
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LoginOutcome {
    /// The user already had a personal account.
    LoggedIn,

    /// The user's personal account was just created, named after their GitHub
    /// handle.
    SignedUp,

    /// The user's personal account couldn't be created because their GitHub
    /// handle is already another account's name, so they have to pick a name
    /// for it.
    AccountNameTaken { github_email: EmailAddress },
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
    /// GitHub refused to exchange the code, e.g. because it expired, was
    /// already used, or doesn't match the code verifier.
    #[display("GitHub refused to exchange the code")]
    #[from(skip)]
    InvalidCode(status::BadRequest),
    /// The GitHub user has no verified email address.
    #[display("the GitHub user has no verified email address")]
    #[from(skip)]
    NoVerifiedEmail(status::Forbidden),
    /// The GitHub user's verified email address isn't a valid
    /// [`EmailAddress`].
    #[display("the GitHub user's email address isn't valid")]
    #[from(skip)]
    InvalidEmail(status::UnprocessableEntity),
    /// GitHub couldn't be reached, or answered with an unexpected response.
    #[display("the request to GitHub failed")]
    #[serde(rename = "github_unavailable")]
    #[from(skip)]
    GitHubUnavailable(status::BadGateway),
    Internal(error::Internal),
}

impl sub60_endpoints_common::Endpoint for Endpoint {
    const METHOD: Method = Method::POST;

    type Head = Path;
    type Body = Json<Request>;
    type Response = Ok<Json<Response>>;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
