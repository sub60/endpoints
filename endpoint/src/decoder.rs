use alloc::sync::Arc;
use core::cell::OnceCell;
use core::cmp::Ordering;
use core::error::Error;

use bytes::Bytes;
use http::StatusCode;
use serde_json::{Map, Value};

use crate::DecodeError;
use crate::decode::Cause;

pub trait Parse<B, T>:
    FnOnce(Input<'_, B>) -> Result<T, DecodeError> + Send
{
}

pub struct Decoder<F> {
    pub(crate) kind: Kind,
    pub(crate) parse: F,
}

pub enum Input<'a, B> {
    Absent,
    Buffered(&'a Buffer),
    Stream(B),
}

pub struct Buffer {
    pub bytes: Bytes,
    fields: OnceCell<Result<Map<String, Value>, Arc<serde_json::Error>>>,
}

// A known status rules out the fallback even if the media type is wrong.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Kind {
    Unknown(StatusCode),
    Fallback,
    WrongType,
    Empty,
    Buffered,
    Stream,
    Ambiguous,
}

impl Buffer {
    pub(crate) fn fields(&self) -> Result<&Map<String, Value>, Cause> {
        self.fields
            .get_or_init(|| {
                serde_json::from_slice(&self.bytes).map_err(Arc::new)
            })
            .as_ref()
            .map_err(|e| Arc::clone(e).into())
    }
}

impl<F> Decoder<F> {
    pub async fn decode<B, T, E, Fut>(
        self,
        body: B,
        read: impl FnOnce(B) -> Fut,
    ) -> Result<T, DecodeError>
    where
        F: Parse<B, T>,
        E: Error + Send + Sync + 'static,
        Fut: Future<Output = Result<Bytes, E>>,
    {
        match self.kind {
            Kind::Unknown(status) => Err(DecodeError::Status(status)),
            Kind::WrongType => Err(DecodeError::MediaType),
            Kind::Ambiguous => Err(DecodeError::Ambiguous),
            Kind::Fallback => (self.parse)(Input::Absent),
            Kind::Stream => (self.parse)(Input::Stream(body)),
            Kind::Empty | Kind::Buffered => {
                let bytes = read(body)
                    .await
                    .map_err(|e| DecodeError::Read(Box::new(e)))?;
                let buffer = Buffer { bytes, fields: OnceCell::new() };
                (self.parse)(Input::Buffered(&buffer))
            },
        }
    }

    pub(crate) fn map<B, T, U>(
        self,
        f: impl FnOnce(T) -> U + Send,
    ) -> Decoder<impl Parse<B, U>>
    where
        F: Parse<B, T>,
    {
        Decoder {
            kind: self.kind,
            parse: move |input: Input<'_, B>| (self.parse)(input).map(f),
        }
    }

    pub(crate) fn or<B, T>(
        self,
        other: Decoder<impl Parse<B, T>>,
    ) -> Decoder<impl Parse<B, T>>
    where
        F: Parse<B, T>,
    {
        let ordering = self.kind.cmp(&other.kind);
        let kind = match (self.kind, other.kind) {
            (Kind::Stream, Kind::Stream | Kind::Buffered)
            | (Kind::Buffered, Kind::Stream) => Kind::Ambiguous,
            (left, right) => left.max(right),
        };
        Decoder {
            kind,
            parse: move |input: Input<'_, B>| match ordering {
                Ordering::Greater => (self.parse)(input),
                Ordering::Less => (other.parse)(input),
                Ordering::Equal => {
                    let Input::Buffered(buffer) = input else {
                        return Err(DecodeError::Ambiguous);
                    };
                    unique(
                        (self.parse)(Input::Buffered(buffer)),
                        (other.parse)(Input::Buffered(buffer)),
                    )
                },
            },
        }
    }
}

impl<B, T, F> Parse<B, T> for F where
    F: FnOnce(Input<'_, B>) -> Result<T, DecodeError> + Send
{
}

fn unique<T>(
    left: Result<T, DecodeError>,
    right: Result<T, DecodeError>,
) -> Result<T, DecodeError> {
    match (left, right) {
        (Ok(_), Ok(_))
        | (Err(DecodeError::Ambiguous), _)
        | (_, Err(DecodeError::Ambiguous)) => Err(DecodeError::Ambiguous),
        (Ok(value), _) | (_, Ok(value)) => Ok(value),
        (Err(DecodeError::UnknownCode), Err(error)) | (Err(error), _) => {
            Err(error)
        },
    }
}
