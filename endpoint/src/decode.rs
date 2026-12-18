use core::error::Error;

use http::StatusCode;

use crate::{Decoder, Parse, Representation};

pub(crate) type Cause = Box<dyn Error + Send + Sync>;

/// Selects a decoder before reading the body.
pub trait Decode<B>: Representation {
    type Head;

    fn select(
        &self,
        head: &Self::Head,
    ) -> Decoder<impl Parse<B, Self::Value> + use<Self, B>>;
}

#[derive(Debug, derive_more::Display, cauchy::Error)]
pub enum DecodeError {
    #[display("unexpected response status {_0}")]
    Status(StatusCode),
    #[display("unsupported content type")]
    MediaType,
    #[display("couldn't read the body: {_0}")]
    Read(Cause),
    #[display("unrecognized JSON error code")]
    UnknownCode,
    #[display("invalid body: {_0}")]
    Invalid(Cause),
    #[display("more than one case matches the body")]
    Ambiguous,
}
