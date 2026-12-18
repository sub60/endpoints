use core::error::Error;
use core::fmt::Display;
use core::marker::PhantomData;
use core::str::FromStr;

use bytes::Bytes;
use http::{HeaderMap, StatusCode};
use schemars::{JsonSchema, SchemaGenerator};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::decoder::Kind;
use crate::format::{Binary, Json, Stream, Text};
use crate::{
    Buffer,
    Case,
    Content,
    Decode,
    DecodeError,
    Decoder,
    Encode,
    EncodedBody,
    EncodedResponse,
    Input,
    Parse,
    Representation,
    WithStatus,
    error,
};

const JSON: &str = "application/json";

pub struct ErrorBody<T, M = ()> {
    code: &'static str,
    message: M,
    marker: PhantomData<fn() -> T>,
}

pub struct Fallback;

pub struct Formatted<T, F> {
    format: F,
    marker: PhantomData<fn() -> T>,
}

pub fn binary(media_type: &'static str) -> Binary {
    Binary(media_type)
}

pub fn json<T>() -> Formatted<T, Json> {
    Formatted::new(Json)
}

pub fn json_error<T>(code: &'static str) -> ErrorBody<T> {
    ErrorBody { code, message: (), marker: PhantomData }
}

pub fn stream<B>(media_type: &'static str) -> Formatted<B, Stream> {
    Formatted::new(Stream(media_type))
}

pub fn text<T>(media_type: &'static str) -> Formatted<T, Text> {
    Formatted::new(Text(media_type))
}

pub fn unit_error<E>(
    code: &'static str,
    message: fn() -> E,
) -> ErrorBody<(), fn() -> E> {
    ErrorBody { code, message, marker: PhantomData }
}

impl<T, F> Formatted<T, F> {
    pub(crate) fn new(format: F) -> Self {
        Self { format, marker: PhantomData }
    }
}

#[derive(Debug, derive_more::Display, cauchy::Error)]
#[display("expected an empty body")]
struct NonEmptyBodyError;

impl Representation for () {
    type Value = ();
    type Case = Case;

    fn visit(&self, _: &mut SchemaGenerator, visit: &mut dyn FnMut(Case)) {
        visit(Case { description: None, content: None });
    }
}

impl<B> Encode<B> for () {
    type Output = EncodedBody<B>;

    fn encode(&self, (): ()) -> Self::Output {
        None
    }
}

impl<B> Decode<B> for () {
    type Head = HeaderMap;

    fn select(&self, _: &HeaderMap) -> Decoder<impl Parse<B, ()> + use<B>> {
        Decoder {
            kind: Kind::Empty,
            parse: |input: Input<'_, B>| {
                let Input::Buffered(input) = input else { unreachable!() };
                if input.bytes.is_empty() {
                    Ok(())
                } else {
                    Err(DecodeError::Invalid(Box::new(NonEmptyBodyError)))
                }
            },
        }
    }
}

impl<T: JsonSchema> Representation for Formatted<T, Json> {
    type Value = T;
    type Case = Case;

    fn visit(
        &self,
        generator: &mut SchemaGenerator,
        visit: &mut dyn FnMut(Case),
    ) {
        visit(case(JSON, generator.subschema_for::<T>()));
    }
}

impl<T: JsonSchema + Serialize, B: From<Bytes>> Encode<B>
    for Formatted<T, Json>
{
    type Output = EncodedBody<B>;

    fn encode(&self, value: T) -> Self::Output {
        let bytes =
            serde_json::to_vec(&value).expect("the value serializes to JSON");
        content(JSON, Bytes::from(bytes).into())
    }
}

impl<T: JsonSchema + DeserializeOwned, B> Decode<B> for Formatted<T, Json> {
    type Head = HeaderMap;

    fn select(
        &self,
        headers: &HeaderMap,
    ) -> Decoder<impl Parse<B, T> + use<B, T>> {
        buffered(headers, JSON, |input| {
            serde_json::from_slice(&input.bytes).map_err(invalid)
        })
    }
}

impl<T: JsonSchema, M> Representation for ErrorBody<T, M> {
    type Value = T;
    type Case = Case;

    fn visit(
        &self,
        generator: &mut SchemaGenerator,
        visit: &mut dyn FnMut(Case),
    ) {
        visit(case(JSON, error::error_schema::<T>(self.code, generator)));
    }
}

impl<T: JsonSchema + Display + Serialize, B: From<Bytes>> Encode<B>
    for ErrorBody<T>
{
    type Output = EncodedBody<B>;

    fn encode(&self, value: T) -> Self::Output {
        let bytes =
            error::encode_error(self.code, &value, format_args!("{value}"))
                .expect("the error serializes to JSON");
        content(JSON, bytes.into())
    }
}

impl<E: Display, B: From<Bytes>> Encode<B> for ErrorBody<(), fn() -> E> {
    type Output = EncodedBody<B>;

    fn encode(&self, (): ()) -> Self::Output {
        let bytes = error::encode_error(
            self.code,
            &(),
            format_args!("{}", (self.message)()),
        )
        .expect("the error serializes to JSON");
        content(JSON, bytes.into())
    }
}

impl<T: JsonSchema + DeserializeOwned, B, M> Decode<B> for ErrorBody<T, M> {
    type Head = HeaderMap;

    fn select(
        &self,
        headers: &HeaderMap,
    ) -> Decoder<impl Parse<B, T> + use<B, M, T>> {
        let code = self.code;
        buffered(headers, JSON, move |input| {
            let fields = input.fields().map_err(DecodeError::Invalid)?;
            if fields.get("code").and_then(serde_json::Value::as_str)
                != Some(code)
            {
                return Err(DecodeError::UnknownCode);
            }
            error::decode_fields(fields).map_err(invalid)
        })
    }
}

impl<T> Representation for Formatted<T, Text> {
    type Value = T;
    type Case = Case;

    fn visit(&self, _: &mut SchemaGenerator, visit: &mut dyn FnMut(Case)) {
        visit(case(
            self.format.0,
            schemars::json_schema!({ "type": "string" }),
        ));
    }
}

impl<T: Display, B: From<Bytes>> Encode<B> for Formatted<T, Text> {
    type Output = EncodedBody<B>;

    fn encode(&self, value: T) -> Self::Output {
        content(self.format.0, Bytes::from(value.to_string()).into())
    }
}

impl<T, B> Decode<B> for Formatted<T, Text>
where
    T: FromStr<Err: Error + Send + Sync + 'static>,
{
    type Head = HeaderMap;

    fn select(
        &self,
        headers: &HeaderMap,
    ) -> Decoder<impl Parse<B, T> + use<B, T>> {
        buffered(headers, self.format.0, |input| {
            core::str::from_utf8(&input.bytes)
                .map_err(invalid)?
                .parse()
                .map_err(invalid)
        })
    }
}

impl Representation for Binary {
    type Value = Bytes;
    type Case = Case;

    fn visit(&self, _: &mut SchemaGenerator, visit: &mut dyn FnMut(Case)) {
        visit(binary_case(self.0));
    }
}

impl<B: From<Bytes>> Encode<B> for Binary {
    type Output = EncodedBody<B>;

    fn encode(&self, value: Bytes) -> Self::Output {
        content(self.0, value.into())
    }
}

impl<B> Decode<B> for Binary {
    type Head = HeaderMap;

    fn select(
        &self,
        headers: &HeaderMap,
    ) -> Decoder<impl Parse<B, Bytes> + use<B>> {
        buffered(headers, self.0, |input| Ok(input.bytes.clone()))
    }
}

impl<B> Representation for Formatted<B, Stream> {
    type Value = B;
    type Case = Case;

    fn visit(&self, _: &mut SchemaGenerator, visit: &mut dyn FnMut(Case)) {
        visit(binary_case(self.format.0));
    }
}

impl<B> Encode<B> for Formatted<B, Stream> {
    type Output = EncodedBody<B>;

    fn encode(&self, value: B) -> Self::Output {
        content(self.format.0, value)
    }
}

impl<B> Decode<B> for Formatted<B, Stream> {
    type Head = HeaderMap;

    fn select(
        &self,
        headers: &HeaderMap,
    ) -> Decoder<impl Parse<B, B> + use<B>> {
        let kind = if has_media_type(headers, self.format.0) {
            Kind::Stream
        } else {
            Kind::WrongType
        };
        Decoder {
            kind,
            parse: |input: Input<'_, B>| {
                let Input::Stream(body) = input else { unreachable!() };
                Ok(body)
            },
        }
    }
}

impl Representation for Fallback {
    type Case = WithStatus<Case>;
    type Value = StatusCode;

    fn visit(&self, _: &mut SchemaGenerator, _: &mut dyn FnMut(Self::Case)) {}
}

impl<B> Encode<B> for Fallback {
    type Output = EncodedResponse<B>;

    fn encode(&self, value: StatusCode) -> Self::Output {
        WithStatus { status: value, body: None }
    }
}

impl<B> Decode<B> for Fallback {
    type Head = http::response::Parts;

    fn select(
        &self,
        parts: &Self::Head,
    ) -> Decoder<impl Parse<B, StatusCode> + use<B>> {
        let status = parts.status;
        Decoder {
            kind: Kind::Fallback,
            parse: move |_: Input<'_, B>| Ok(status),
        }
    }
}

fn binary_case(media_type: &'static str) -> Case {
    case(
        media_type,
        schemars::json_schema!({ "type": "string", "format": "binary" }),
    )
}

fn buffered<B, T, P: FnOnce(&Buffer) -> Result<T, DecodeError> + Send>(
    headers: &HeaderMap,
    media_type: &'static str,
    parse: P,
) -> Decoder<impl Parse<B, T> + use<B, T, P>> {
    let kind = if has_media_type(headers, media_type) {
        Kind::Buffered
    } else {
        Kind::WrongType
    };
    Decoder {
        kind,
        parse: move |input: Input<'_, B>| {
            let Input::Buffered(buffer) = input else { unreachable!() };
            parse(buffer)
        },
    }
}

fn case(media_type: &'static str, schema: schemars::Schema) -> Case {
    Case { description: None, content: content(media_type, schema) }
}

fn content<T>(media_type: &'static str, value: T) -> Option<Content<T>> {
    Some(Content { media_type, value })
}

fn has_media_type(headers: &HeaderMap, media_type: &str) -> bool {
    fn essence(media_type: &str) -> &str {
        media_type.split(';').next().unwrap_or_default().trim()
    }

    headers
        .get(http::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| {
            essence(value).eq_ignore_ascii_case(essence(media_type))
        })
}

fn invalid(e: impl Error + Send + Sync + 'static) -> DecodeError {
    DecodeError::Invalid(Box::new(e))
}
