//! Compatibility with axum.

use ::axum::body::Body;
use ::axum::extract::rejection::RawPathParamsRejection;
use ::axum::extract::{FromRequestParts, RawPathParams};
use ::axum::response::{IntoResponse, Response};
use http::request::Parts;

use crate::error::{self, RequestError};
use crate::{
    DecodeError,
    Encode,
    EncodedResponse,
    HeadDecodeError,
    PathParams,
    PathParamsError,
    Response as WireResponse,
};

/// The rejection returned when [`PathParams`] can't be extracted from a
/// request.
#[derive(Debug, derive_more::Display, cauchy::Error)]
pub enum PathParamsRejection {
    /// The path's parameters couldn't be read.
    #[display("{_0}")]
    Raw(RawPathParamsRejection),

    /// The path's parameters didn't parse.
    #[display("{_0}")]
    Parse(PathParamsError),
}

/// Extracts the path parameters of a request, for the `FromRequestParts` impls
/// the derive macro expands to.
#[doc(hidden)]
pub async fn from_request_parts<T: PathParams, S: Send + Sync>(
    parts: &mut Parts,
    state: &S,
) -> Result<T, PathParamsRejection> {
    let params = RawPathParams::from_request_parts(parts, state)
        .await
        .map_err(PathParamsRejection::Raw)?;

    T::parse(&mut params.iter()).map_err(PathParamsRejection::Parse)
}

/// Returns the axum response holding `response`.
pub fn into_response<T>(response: T) -> Response
where
    T: WireResponse<Repr: Encode<Body, Output = EncodedResponse<Body>>>,
{
    T::response_repr().encode_response(response).map(Option::unwrap_or_default)
}

impl IntoResponse for DecodeError {
    #[inline]
    fn into_response(self) -> Response {
        RequestError::from(self).into_response()
    }
}

impl IntoResponse for RequestError {
    #[inline]
    fn into_response(self) -> Response {
        into_response(self)
    }
}

impl IntoResponse for HeadDecodeError {
    #[inline]
    fn into_response(self) -> Response {
        RequestError::from(self).into_response()
    }
}

impl IntoResponse for PathParamsError {
    #[inline]
    fn into_response(self) -> Response {
        RequestError::from(self).into_response()
    }
}

impl IntoResponse for PathParamsRejection {
    fn into_response(self) -> Response {
        match self {
            Self::Raw(rejection) if rejection.status().is_server_error() => {
                RequestError::Internal(error::Internal).into_response()
            },
            Self::Raw(_) => RequestError::InvalidRequest(error::InvalidRequest)
                .into_response(),
            Self::Parse(err) => err.into_response(),
        }
    }
}
