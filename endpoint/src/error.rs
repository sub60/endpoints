//! The errors endpoints respond with.

use bytes::Bytes;
use http::StatusCode;
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde_json::{Map, Value};
use sub60_types::Permission;

use crate::format::JsonError;
use crate::{Body, DecodeError, HeadDecodeError, PathParamsError, Status};

/// The request has no token, or its token is invalid, expired or of a kind the
/// endpoint doesn't take.
#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    Hash,
    derive_more::Display,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    Body,
    Status,
)]
#[body(JsonError)]
#[display("the request needs a valid token")]
#[status(StatusCode::UNAUTHORIZED)]
pub struct Unauthorized;

/// The request's principal is missing permissions the request needs.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    derive_more::Display,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    Body,
    Status,
)]
#[body(JsonError)]
#[display("the request's principal is missing permissions")]
#[status(StatusCode::FORBIDDEN)]
pub struct Forbidden {
    /// The permissions the principal is missing.
    pub missing: Vec<Permission>,
}

/// Nothing exists at the request's path, or the request's principal doesn't
/// have access to it.
#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    Hash,
    derive_more::Display,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    Body,
    Status,
)]
#[body(JsonError)]
#[display("there's nothing at the request's path")]
#[status(StatusCode::NOT_FOUND)]
pub struct NotFound;

/// The request's path, query or body didn't parse.
#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    Hash,
    derive_more::Display,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    Body,
    Status,
)]
#[body(JsonError)]
#[display("the request is invalid")]
#[status(StatusCode::BAD_REQUEST)]
pub struct InvalidRequest;

/// The request's cursor isn't a `next_cursor` the list returned.
#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    Hash,
    derive_more::Display,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    Body,
    Status,
)]
#[body(JsonError)]
#[display("the request's cursor is invalid")]
#[status(StatusCode::BAD_REQUEST)]
pub struct InvalidCursor;

/// The request's body is longer than the endpoint can accept.
#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    Hash,
    derive_more::Display,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    Body,
    Status,
)]
#[body(JsonError)]
#[display("the request's body is too long")]
#[status(StatusCode::PAYLOAD_TOO_LARGE)]
pub struct PayloadTooLarge;

/// The request's `Content-Type` isn't the media type of the endpoint's body.
#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    Hash,
    derive_more::Display,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    Body,
    Status,
)]
#[body(JsonError)]
#[display("the request's Content-Type isn't the one the endpoint takes")]
#[status(StatusCode::UNSUPPORTED_MEDIA_TYPE)]
pub struct UnsupportedMediaType;

/// The endpoint at the request's path doesn't take the request's method.
#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    Hash,
    derive_more::Display,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    Body,
    Status,
)]
#[body(JsonError)]
#[display("the endpoint at the request's path doesn't take its method")]
#[status(StatusCode::METHOD_NOT_ALLOWED)]
pub struct MethodNotAllowed;

/// A charge the customer's payment method declined.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    derive_more::Display,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    Body,
    Status,
)]
#[body(JsonError, name = "payment_failed")]
#[display("the payment failed: {reason}")]
#[status(StatusCode::PAYMENT_REQUIRED)]
pub struct DeclinedCharge {
    pub reason: String,
}

/// The server failed to handle the request.
#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    Hash,
    derive_more::Display,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    Body,
    Status,
)]
#[body(JsonError)]
#[display("the server failed to handle the request")]
#[status(StatusCode::INTERNAL_SERVER_ERROR)]
pub struct Internal;

/// The ways a request can fail before it reaches an endpoint, e.g. when its
/// path matches no endpoint.
#[derive(
    Debug, Copy, Clone, PartialEq, Eq, Hash, derive_more::Display, Body, Status,
)]
pub enum RequestError {
    InvalidRequest(InvalidRequest),
    PayloadTooLarge(PayloadTooLarge),
    UnsupportedMediaType(UnsupportedMediaType),
    NotFound(NotFound),
    MethodNotAllowed(MethodNotAllowed),
    Internal(Internal),
}

pub(crate) fn error_schema<T: JsonSchema>(
    code: &'static str,
    generator: &mut SchemaGenerator,
) -> Schema {
    let mut schema = Value::from(T::json_schema(generator));

    if schema.get("properties").is_some() {
        schema = generator.subschema_for::<T>().into();
    }

    let fields =
        schema.as_object_mut().expect("the schema of an error is an object");

    // Unit structs need an object schema for the code and message fields.
    fields.insert("type".to_owned(), "object".into());

    if let Some(properties) = fields
        .entry("properties")
        .or_insert_with(|| Value::Object(Map::new()))
        .as_object_mut()
    {
        properties.insert(
            "code".to_owned(),
            serde_json::json!({ "type": "string", "const": code }),
        );
        properties.insert(
            "message".to_owned(),
            serde_json::json!({
                "description": "What went wrong, as a sentence for people.",
                "type": "string",
            }),
        );
    }

    if let Some(required) = fields
        .entry("required")
        .or_insert_with(|| Value::Array(Vec::new()))
        .as_array_mut()
    {
        required.extend(["code".into(), "message".into()]);
    }

    schema.try_into().expect("the schema is still an object")
}

pub(crate) fn decode_fields<T: serde::de::DeserializeOwned>(
    fields: &Map<String, Value>,
) -> Result<T, serde_json::Error> {
    #[derive(serde::Deserialize)]
    struct Fields<T> {
        #[serde(flatten)]
        error: T,
    }

    let payload = fields
        .iter()
        .filter(|(key, _)| !matches!(key.as_str(), "code" | "message"))
        .map(|(key, value)| (key.as_str(), value));
    let deserializer = serde::de::value::MapDeserializer::new(payload);
    serde::Deserialize::deserialize(deserializer).map(|Fields { error }| error)
}

pub(crate) fn encode_error<T: serde::Serialize>(
    code: &'static str,
    error: &T,
    message: core::fmt::Arguments<'_>,
) -> Result<Bytes, serde_json::Error> {
    #[derive(serde::Serialize)]
    struct Fields<'a, T> {
        code: &'static str,
        #[serde(flatten)]
        error: &'a T,
        message: core::fmt::Arguments<'a>,
    }

    let fields = Fields { code, error, message };
    serde_json::to_vec(&fields).map(Bytes::from)
}

impl From<HeadDecodeError> for RequestError {
    #[inline]
    fn from(error: HeadDecodeError) -> Self {
        match error {
            HeadDecodeError::Path(error) => error.into(),
            HeadDecodeError::Query(_) | HeadDecodeError::Headers(_) => {
                Self::InvalidRequest(InvalidRequest)
            },
        }
    }
}

impl From<DecodeError> for RequestError {
    fn from(error: DecodeError) -> Self {
        match error {
            DecodeError::MediaType => {
                Self::UnsupportedMediaType(UnsupportedMediaType)
            },
            _ => Self::InvalidRequest(InvalidRequest),
        }
    }
}

impl From<PathParamsError> for RequestError {
    #[inline]
    fn from(error: PathParamsError) -> Self {
        match error {
            PathParamsError::Invalid { .. } => {
                Self::InvalidRequest(InvalidRequest)
            },
            // A route whose template and parameters disagree is a bug on the
            // server.
            PathParamsError::Missing(_)
            | PathParamsError::UnexpectedName { .. } => {
                Self::Internal(Internal)
            },
        }
    }
}
