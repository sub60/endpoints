//! The `POST /{account}/{cache}/nar-multiparts/{upload_id}/complete` endpoint.
//!
//! Completes a multipart upload.

use http::{Method, StatusCode};
use nix_types::Nix32Digest;
use smallvec::SmallVec;
use sub60_endpoint::PathParams;
use sub60_endpoint::format::Json;
use sub60_types::Etag;

use crate::CachePath;
use crate::nar_multiparts::UploadId;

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
