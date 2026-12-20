//! The `POST /auth/github/sign-in` endpoint.
//!
//! This endpoint is used to start signing in with GitHub, and it returns the
//! URL of GitHub's page asking the person to authorize sub60.

use http::{Method, StatusCode};
use sub60_endpoint::PathParams;
use sub60_endpoint::format::{Json, JsonError};
use url::Url;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PathParams)]
#[route("/auth/github/sign-in")]
pub struct Path;

#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    sub60_endpoint::Body,
)]
#[body(Json)]
#[schemars(rename = "GitHubSignInRequest")]
pub struct Request {
    /// The URL GitHub redirects the browser to once the person has authorized
    /// sub60. It must be one of the callback URLs registered on sub60's GitHub
    /// App.
    pub redirect_url: Url,
}

#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    sub60_endpoint::Body,
    sub60_endpoint::Status,
)]
#[body(Json)]
#[status(StatusCode::OK)]
#[schemars(rename = "GitHubSignInResponse")]
pub struct Response {
    /// The URL of GitHub's authorization page.
    pub authorize_url: Url,

    /// The random value in the [authorization URL](Self::authorize_url). The
    /// client must keep it until GitHub redirects the browser to
    /// [`redirect_url`](Request::redirect_url), and refuse the redirect unless
    /// its `state` query parameter matches this.
    pub state: String,

    /// The PKCE code verifier whose challenge is in the
    /// [authorization URL](Self::authorize_url). The client must keep it
    /// secret until GitHub redirects the browser to
    /// [`redirect_url`](Request::redirect_url), and then send it with the
    /// redirect's `code` to the [callback](crate::auth_github_callback)
    /// endpoint to finish the sign-in.
    pub code_verifier: String,
}

#[derive(
    Debug, derive_more::Display, sub60_endpoint::Body, sub60_endpoint::Status,
)]
pub enum Error {
    /// The redirect URL's scheme isn't `http` or `https`.
    #[display("the redirect URL isn't an HTTP(S) URL")]
    #[body(JsonError)]
    #[status(StatusCode::BAD_REQUEST)]
    InvalidRedirectUrl,
}

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::POST;

    type Head = Path;
    type Body = Request;
    type Response = Result<Response, Error>;
}
