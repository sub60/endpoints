//! The `POST /{account}/{cache}/missing-narinfos` endpoint.
//!
//! Returns which of the given NARInfos the cache doesn't have.
//!
//! It answers what a `HEAD` request for each of the NARInfos would, in a single
//! request.

use core::str::FromStr;
use core::{fmt, ops};

use http::{Method, StatusCode};
use nix_types::{StoreHash, StoreHashFromStrError};
use sub60_endpoint::PathParams;
use sub60_endpoint::format::Text;

use crate::CachePath;

/// The maximum number of store hashes in a request.
pub const MAX_STORE_HASHES: usize = 10_000;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

/// The path parameters of the endpoint's requests.
#[derive(Debug, Clone, PartialEq, Eq, derive_more::AsRef, PathParams)]
#[route(CachePath + "/missing-narinfos")]
pub struct Path {
    /// The cache the NARInfos are in.
    #[as_ref]
    pub cache: CachePath,
}

/// The store hashes of the NARInfos to look up, at most [`MAX_STORE_HASHES`] of
/// them.
#[derive(Debug, Clone, Default, PartialEq, Eq, sub60_endpoint::Body)]
#[body(Text("text/plain; charset=utf-8"))]
pub struct Request(pub StoreHashes);

/// The store hashes of the requested NARInfos the cache doesn't have, in the
/// order they were requested.
#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    Eq,
    sub60_endpoint::Body,
    sub60_endpoint::Status,
)]
#[body(Text("text/plain; charset=utf-8"))]
#[status(StatusCode::OK)]
pub struct Response(pub StoreHashes);

/// A list of store hashes, written one per line.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StoreHashes(pub Vec<StoreHash>);

/// The type of error that can occur when parsing a string into [`StoreHashes`].
#[derive(Debug, PartialEq, Eq, derive_more::Display, cauchy::Error)]
#[display("line {line}: {error}")]
pub struct StoreHashesFromStrError {
    /// The line with the invalid store hash, starting from 1.
    pub line: usize,

    /// Why the line isn't a valid store hash.
    pub error: StoreHashFromStrError,
}

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::POST;

    type Head = Path;
    type Body = Request;
    type Response = Result<Response, StatusCode>;
}

impl fmt::Display for StoreHashes {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|store_hash| writeln!(f, "{store_hash}"))
    }
}

impl ops::Deref for StoreHashes {
    type Target = [StoreHash];

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl FromStr for StoreHashes {
    type Err = StoreHashesFromStrError;

    #[inline]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.lines()
            .enumerate()
            .map(|(idx, line)| {
                line.parse().map_err(|error| StoreHashesFromStrError {
                    line: idx + 1,
                    error,
                })
            })
            .collect::<Result<_, _>>()
            .map(Self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn store_hashes_round_trip() {
        let store_hashes = StoreHashes(vec![
            "0123456789abcdfghijklmnpqrsvwxyz".parse().unwrap(),
            "zyxwvsrqpnmlkjihgfdcba9876543210".parse().unwrap(),
        ]);

        assert_eq!(
            store_hashes.to_string().parse::<StoreHashes>().unwrap(),
            store_hashes,
        );
    }
}
