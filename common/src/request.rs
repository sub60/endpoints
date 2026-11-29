//! TODO: docs.

use serde::de::value::MapDeserializer;
use serde::de::{self, Visitor};

use crate::body::{self, Body, Decode};

/// A request with query parameters `Q` and body `B`.
pub type WithQuery<Q, B = ()> = WithParts<Q, (), B>;

/// A request with header parameters `H` and body `B`.
pub type WithHeaders<H, B = ()> = WithParts<(), H, B>;

/// TODO: docs.
pub trait Request {
    /// TODO: docs.
    type Query: schemars::JsonSchema;

    /// TODO: docs.
    type Headers: schemars::JsonSchema;

    /// TODO: docs.
    type Body: Body;

    /// TODO: docs.
    fn from_parts(
        query: Self::Query,
        headers: Self::Headers,
        body: Self::Body,
    ) -> Self;
}

/// TODO: docs.
#[derive(Debug, derive_more::Display, cauchy::Error)]
pub enum DecodeError<E> {
    /// The request's `Content-Type` isn't the body's media type.
    #[display("the request's Content-Type must be {expected}")]
    MediaType {
        /// The body's media type.
        expected: &'static str,
    },

    /// The request's query string doesn't parse into the query parameters.
    #[display("the request's query string is invalid: {_0}")]
    Query(serde_urlencoded::de::Error),

    /// The request's headers don't parse into the header parameters.
    #[display("the request's headers are invalid: {_0}")]
    Headers(de::value::Error),

    /// The request's body bytes don't decode.
    #[display("the request's body is invalid: {_0}")]
    Body(E),
}

/// A request with query parameters `Q`, header parameters `H` and body `B`.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct WithParts<Q = (), H = (), B = ()> {
    pub query: Q,
    pub headers: H,
    pub body: B,
}

/// A deserializer of the header parameters in a request's headers, skipping the
/// values that aren't visible ASCII.
struct HeadersDeserializer<'a>(&'a http::HeaderMap);

/// TODO: docs.
pub fn decode<R>(
    parts: &http::request::Parts,
    body: &[u8],
) -> Result<R, DecodeError<<R::Body as Decode>::Error>>
where
    R: Request<
            Query: serde::de::DeserializeOwned,
            Headers: serde::de::DeserializeOwned,
            Body: Decode,
        >,
{
    if let Some(expected) = R::Body::MEDIA_TYPE
        && !body::has_media_type(&parts.headers, expected)
    {
        return Err(DecodeError::MediaType { expected });
    }

    let query =
        serde_urlencoded::from_str(parts.uri.query().unwrap_or_default())
            .map_err(DecodeError::Query)?;

    let headers =
        serde::Deserialize::deserialize(HeadersDeserializer(&parts.headers))
            .map_err(DecodeError::Headers)?;

    let body = R::Body::decode(body).map_err(DecodeError::Body)?;

    Ok(R::from_parts(query, headers, body))
}

impl<B: Body> Request for B {
    type Query = ();
    type Headers = ();
    type Body = Self;

    #[inline]
    fn from_parts((): (), (): (), body: Self) -> Self {
        body
    }
}

impl<Q, H, B> Request for WithParts<Q, H, B>
where
    Q: schemars::JsonSchema,
    H: schemars::JsonSchema,
    B: Body,
{
    type Query = Q;
    type Headers = H;
    type Body = B;

    #[inline]
    fn from_parts(query: Q, headers: H, body: B) -> Self {
        Self { query, headers, body }
    }
}

impl<'de> de::Deserializer<'de> for HeadersDeserializer<'_> {
    type Error = de::value::Error;

    fn deserialize_any<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        let headers = self.0.iter().filter_map(|(name, value)| {
            Some((name.as_str(), value.to_str().ok()?))
        });

        visitor.visit_map(MapDeserializer::new(headers))
    }

    #[inline]
    fn deserialize_unit<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        visitor.visit_unit()
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf option unit_struct newtype_struct seq tuple
        tuple_struct map struct enum identifier ignored_any
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::Json;

    #[derive(
        Debug,
        PartialEq,
        serde::Serialize,
        serde::Deserialize,
        schemars::JsonSchema,
    )]
    struct Limit {
        limit: u32,
    }

    #[derive(Debug, PartialEq, serde::Deserialize, schemars::JsonSchema)]
    #[serde(rename_all = "kebab-case")]
    struct Signature {
        x_signature: String,
    }

    fn decode_from<R>(
        uri: &str,
        headers: &[(&str, &str)],
        body: &str,
    ) -> Result<R, DecodeError<<R::Body as Decode>::Error>>
    where
        R: Request<
                Query: serde::de::DeserializeOwned,
                Headers: serde::de::DeserializeOwned,
                Body: Decode,
            >,
    {
        let mut request = http::Request::builder().uri(uri);

        for &(name, value) in headers {
            request = request.header(name, value);
        }

        let (parts, ()) =
            request.body(()).expect("the request is valid").into_parts();

        decode(&parts, body.as_bytes())
    }

    #[test]
    fn query_and_json_body() {
        let request = decode_from::<WithQuery<Limit, Json<Limit>>>(
            "/?limit=3",
            &[("Content-Type", "application/json; charset=utf-8")],
            r#"{"limit":4}"#,
        )
        .expect("the request decodes");

        assert_eq!(request.query, Limit { limit: 3 });
        assert_eq!(request.body, Json(Limit { limit: 4 }));
    }

    #[test]
    fn query_headers_and_json_body() {
        let request = decode_from::<WithParts<Limit, Signature, Json<Limit>>>(
            "/?limit=3",
            &[
                ("Content-Type", "application/json"),
                ("X-Signature", "abc"),
                ("X-Other", "def"),
            ],
            r#"{"limit":4}"#,
        )
        .expect("the request decodes");

        assert_eq!(request.query, Limit { limit: 3 });
        assert_eq!(
            request.headers,
            Signature { x_signature: "abc".to_owned() }
        );
        assert_eq!(request.body, Json(Limit { limit: 4 }));
    }

    #[test]
    fn missing_header() {
        let error =
            decode_from::<WithHeaders<Signature>>("/", &[], "").unwrap_err();

        assert!(matches!(error, DecodeError::Headers(_)));
    }

    #[test]
    fn json_body_needs_its_content_type() {
        let error =
            decode_from::<Json<Limit>>("/", &[], r#"{"limit":4}"#).unwrap_err();

        assert!(matches!(error, DecodeError::MediaType { .. }));
    }

    #[test]
    fn empty_body_rejects_bytes() {
        let error = decode_from::<()>("/", &[], "{}").unwrap_err();

        assert!(matches!(error, DecodeError::Body(_)));
    }

    #[test]
    fn invalid_query() {
        let error = decode_from::<WithQuery<Limit>>("/?limit=many", &[], "")
            .unwrap_err();

        assert!(matches!(error, DecodeError::Query(_)));
    }
}
