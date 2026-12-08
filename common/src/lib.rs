//! TODO: docs.

#![allow(incomplete_features)]

extern crate alloc;
// The derive macros name this crate `sub60_endpoints`.
extern crate self as sub60_endpoints;

mod account_name;
#[cfg(feature = "axum")]
pub mod axum;
pub mod body;
mod bounded_vec;
mod cache_name;
mod cursor;
mod email_address;
mod endpoint;
pub mod error;
mod path_params;
mod permission;
pub mod request;
mod resource;
pub mod response;
pub mod status;
mod timestamp;

pub use account_name::{AccountName, AccountNameFromStrError};
pub use bounded_vec::{BoundedVec, BoundedVecTooLong};
pub use cache_name::{CacheName, CacheNameFromStrError};
pub use cursor::Cursor;
pub use email_address::{EmailAddress, EmailAddressFromStrError};
pub use endpoint::{Endpoint, EndpointVisitor};
#[doc(hidden)]
pub use path_params::__private;
pub use path_params::{PathParams, PathParamsError};
pub use permission::{
    Action,
    ActionFromStrError,
    Blocked,
    Permission,
    PermissionPattern,
};
pub use resource::{
    AccountId,
    AnyResourceId,
    AnyoneId,
    CacheId,
    CiBindingId,
    CiJobId,
    IdentityId,
    InvoiceId,
    PaymentMethodId,
    Resource,
    ResourceFromStrError,
    ResourceId,
    ResourceIdFromBytesError,
    ResourceIdFromStrError,
    ResourceIdKindMismatchError,
    RobotId,
    SessionId,
    TokenId,
    UserId,
};
pub use sub60_endpoints_macros::{Alternatives, Statuses};
pub use timestamp::Timestamp;
