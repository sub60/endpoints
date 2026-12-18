extern crate alloc;
extern crate self as sub60_endpoint;

#[cfg(feature = "axum")]
pub mod axum;
pub mod error;
pub mod format;

#[doc(hidden)]
pub mod __private {
    #[cfg(feature = "axum")]
    pub use ::axum;
    pub use const_format::concatcp;
    pub use http::StatusCode;
    pub use schemars;

    #[cfg(feature = "axum")]
    pub use crate::axum::from_request_parts;
    pub use crate::path_params::{parse_param, push_param};
}

mod body;
mod builtin;
mod combinator;
mod decode;
mod decoder;
mod encode;
mod endpoint;
mod head;
mod path_params;
mod representation;
mod response;
mod status;
mod with_statuses;

pub use body::Body;
pub use builtin::{
    ErrorBody,
    Fallback,
    Formatted,
    binary,
    json,
    json_error,
    stream,
    text,
    unit_error,
};
pub use combinator::{Described, Either, Map, WithStatus};
pub use decode::{Decode, DecodeError};
pub use decoder::{Buffer, Decoder, Input, Parse};
pub use encode::{Encode, EncodedBody, EncodedResponse, write};
pub use endpoint::{AuthScheme, Endpoint, EndpointVisitor};
pub use format::Binary;
pub use head::{
    Head,
    HeadDecodeError,
    WithHeaders,
    WithParts,
    WithQuery,
    decode_head,
};
pub use path_params::{PathParams, PathParamsError};
pub use representation::{Case, Content, Representation};
pub use response::{NoContent, Response};
pub use status::Status;
pub use with_statuses::WithStatuses;
