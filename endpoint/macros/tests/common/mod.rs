use core::convert::Infallible;
use core::pin::pin;
use core::task::{Context, Poll, Waker};

use bytes::Bytes;
use sub60_endpoint::{
    Content,
    DecodeError,
    Decoder,
    EncodedBody,
    Parse,
    Representation,
};

pub const JSON: &str = "application/json";

pub fn cases<R: Representation>(repr: R) -> Vec<R::Case> {
    let mut cases = Vec::new();
    repr.visit(&mut schemars::SchemaGenerator::default(), &mut |case| {
        cases.push(case)
    });
    cases
}

pub fn content(
    media_type: &'static str,
    body: &'static str,
) -> EncodedBody<Bytes> {
    Some(Content { media_type, value: Bytes::from_static(body.as_bytes()) })
}

pub fn decode<T>(
    decoder: Decoder<impl Parse<Bytes, T>>,
    bytes: Bytes,
) -> Result<T, DecodeError> {
    let mut result = pin!(
        decoder.decode(bytes, |b| core::future::ready(Ok::<_, Infallible>(b)))
    );
    match result.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("the body is already buffered"),
    }
}

pub fn json(body: &'static str) -> EncodedBody<Bytes> {
    content(JSON, body)
}
