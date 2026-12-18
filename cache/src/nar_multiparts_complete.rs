//! The `POST /{account}/{cache}/nar-multiparts/{upload_id}/complete` endpoint.
//!
//! Completes a multipart upload.

use core::fmt;
use core::str::FromStr;

use http::{Method, StatusCode};
use nix_types::Nix32Digest;
use smallvec::SmallVec;
use sub60_endpoint::PathParams;
use sub60_endpoint::format::Json;

use crate::CachePath;
use crate::nar_multiparts::UploadId;

type Md5Digest = [u8; 16];

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

/// The path parameters of the endpoint's requests.
#[derive(Debug, Clone, PartialEq, Eq, derive_more::AsRef, PathParams)]
#[route(CachePath + "/nar-multiparts/{upload_id}/complete")]
pub struct Path<Id = UploadId> {
    /// The cache the NAR is uploaded to.
    #[as_ref]
    pub cache: CachePath,

    /// The ID of the upload.
    pub upload_id: Id,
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
)]
#[body(Json)]
pub struct Request {
    /// The list of [`Etag`]s returned by the `UploadPart` requests to the
    /// cache's object storage.
    ///
    /// The [`Etag`]s must be in order, i.e. the first one must be the one
    /// returned by uploading part 1, the second one by uploading part 2, etc.
    pub etags: SmallVec<[Etag; 8]>,
}

#[derive(
    Debug, Clone, PartialEq, Eq, sub60_endpoint::Body, sub60_endpoint::Status,
)]
pub enum Response {
    /// The NAR was stored.
    #[status(StatusCode::CREATED)]
    Created(ResponseBody),

    /// The NAR already existed, e.g. because another upload of it completed
    /// first, and this upload was discarded.
    #[status(StatusCode::OK)]
    AlreadyExists(ResponseBody),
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
)]
#[body(Json)]
pub struct ResponseBody {
    /// The SHA-256 hash of the uploaded NAR.
    #[schemars(with = "String")]
    pub file_hash: Nix32Digest<32>,
}

#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    schemars::JsonSchema,
    serde_with::SerializeDisplay,
    serde_with::DeserializeFromStr,
)]
#[schemars(
    with = "String",
    description = "",
    extend("pattern" = "^[0-9A-Fa-f]{32}$")
)]
pub struct Etag(Md5Digest);

/// The type of error that can occur when parsing a string into an [`Etag`].
#[derive(Debug, Copy, Clone, derive_more::Display, cauchy::Error)]
pub enum EtagFromStrError {
    /// The string's format is not a 32-character hexadecimal MD5 digest.
    #[display("Etag must be a 32-character hexadecimal MD5 digest")]
    InvalidFormat,

    /// The string contains a non-hexadecimal character.
    #[display("Etag contains a non-hexadecimal character")]
    InvalidHex,
}

impl Response {
    #[inline]
    pub fn body(&self) -> &ResponseBody {
        match self {
            Self::Created(body) | Self::AlreadyExists(body) => body,
        }
    }
}

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::POST;

    type Head = Path;
    type Body = Request;
    type Response = Result<Response, StatusCode>;
}

impl fmt::Display for Etag {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|byte| write!(f, "{byte:02x}"))
    }
}

impl FromStr for Etag {
    type Err = EtagFromStrError;

    #[inline]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        fn decode_nibble(byte: u8) -> Result<u8, EtagFromStrError> {
            match byte {
                b'0'..=b'9' => Ok(byte - b'0'),
                b'a'..=b'f' => Ok(byte - b'a' + 10),
                b'A'..=b'F' => Ok(byte - b'A' + 10),
                _ => Err(EtagFromStrError::InvalidHex),
            }
        }

        let bytes = s.as_bytes();

        if bytes.len() != 32 {
            return Err(EtagFromStrError::InvalidFormat);
        }

        let mut digest = [0; 16];

        for (idx, byte) in digest.iter_mut().enumerate() {
            let high = decode_nibble(bytes[idx * 2])?;
            let low = decode_nibble(bytes[idx * 2 + 1])?;
            *byte = high << 4 | low;
        }

        Ok(Self(digest))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn etag_display_from_str_roundtrip() {
        let etag = "d41d8cd98f00b204e9800998ecf8427e".parse::<Etag>().unwrap();
        assert_eq!(etag.to_string(), "d41d8cd98f00b204e9800998ecf8427e");
        assert_eq!(etag.to_string().parse::<Etag>().unwrap(), etag);
    }
}
