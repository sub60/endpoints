//! The `POST /accounts` endpoint.
//!
//! Creates a user's personal account, or an org owned by a personal account.

use core::fmt;
use core::str::FromStr;

use http::Method;
use sub60_endpoints_common::body::{Json, WithMessage};
use sub60_endpoints_common::request::WithQuery;
use sub60_endpoints_common::response::{Created, WithStatusOf};
use sub60_endpoints_common::{
    AccountId,
    AccountName,
    AnyResourceId,
    EmailAddress,
    PathParams,
    ResourceIdFromStrError,
    ResourceIdKind,
    ResourceIdKindMismatchError,
    UserId,
    error,
    status,
};

use crate::Account;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PathParams)]
#[route("/accounts")]
pub struct Path;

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
    pub owner: Owner,
}

#[derive(
    Copy,
    Clone,
    PartialEq,
    Eq,
    Hash,
    schemars::JsonSchema,
    serde_with::SerializeDisplay,
    serde_with::DeserializeFromStr,
)]
#[schemars(rename = "AccountOwner", untagged)]
pub enum Owner {
    User(UserId),
    Account(AccountId),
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
#[schemars(rename = "CreateAccountRequest")]
pub struct Request {
    pub name: AccountName,
    pub billing_email: EmailAddress,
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
    /// The owner doesn't exist, or the caller has no access to it.
    Forbidden(error::Forbidden),
    Internal(error::Internal),
    NotFound(error::NotFound),
    Unauthorized(error::Unauthorized),
    /// Another account has the name, ignoring case.
    #[display("the name is already taken by another account")]
    #[from(skip)]
    NameTaken(status::Conflict),
    #[display("the user already has a personal account")]
    #[from(skip)]
    PersonalAccountExists(status::Conflict),
    #[display("the owner is an org, not a personal account")]
    #[from(skip)]
    NotAPersonalAccount(status::BadRequest),
}

impl sub60_endpoints_common::Endpoint for Endpoint {
    const METHOD: Method = Method::POST;

    type Head = WithQuery<Path, Query>;
    type Body = Json<Request>;
    type Response = Created<Json<Account>>;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}

impl fmt::Debug for Owner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::User(id) => id.fmt(f),
            Self::Account(id) => id.fmt(f),
        }
    }
}

impl fmt::Display for Owner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::User(id) => id.fmt(f),
            Self::Account(id) => id.fmt(f),
        }
    }
}

impl FromStr for Owner {
    type Err = ResourceIdFromStrError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse::<AnyResourceId>()?
            .try_into()
            .map_err(|_| ResourceIdFromStrError)
    }
}

impl From<Owner> for AnyResourceId {
    fn from(owner: Owner) -> Self {
        match owner {
            Owner::User(id) => id.into(),
            Owner::Account(id) => id.into(),
        }
    }
}

impl TryFrom<AnyResourceId> for Owner {
    type Error = ResourceIdKindMismatchError;

    fn try_from(id: AnyResourceId) -> Result<Self, Self::Error> {
        match id.kind() {
            ResourceIdKind::User => id.try_into().map(Self::User),
            ResourceIdKind::Account => id.try_into().map(Self::Account),
            _ => Err(ResourceIdKindMismatchError),
        }
    }
}
