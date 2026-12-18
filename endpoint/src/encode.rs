use http::{HeaderMap, HeaderValue, header};

use crate::{Content, Representation, WithStatus};

pub type EncodedBody<B> = Option<Content<B>>;
pub type EncodedResponse<B> = WithStatus<EncodedBody<B>>;

pub trait Encode<B>: Representation {
    type Output;

    fn encode(&self, value: Self::Value) -> Self::Output;

    fn encode_response(&self, value: Self::Value) -> http::Response<Option<B>>
    where
        Self: Encode<B, Output = EncodedResponse<B>>,
    {
        let WithStatus { status, body } = self.encode(value);
        let mut response = http::Response::new(None);
        *response.status_mut() = status;
        *response.body_mut() = write(response.headers_mut(), body);
        response
    }
}

pub fn write<B>(headers: &mut HeaderMap, content: EncodedBody<B>) -> Option<B> {
    match content {
        Some(Content { media_type, value }) => {
            headers.insert(
                header::CONTENT_TYPE,
                HeaderValue::from_static(media_type),
            );
            Some(value)
        },
        None => {
            headers.remove(header::CONTENT_TYPE);
            None
        },
    }
}
