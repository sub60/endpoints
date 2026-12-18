use core::convert::Infallible;
use core::pin::pin;
use core::task::{Context, Poll, Waker};

use bytes::Bytes;
use http::{HeaderMap, HeaderValue, StatusCode, header};
use sub60_endpoint::{
    Decode,
    DecodeError,
    Fallback,
    Representation,
    binary,
    json,
    stream,
    text,
    write,
};

const JSON: &str = "application/json";
const NAR: &str = "application/x-nix-nar";

fn headers(media_type: &'static str) -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(media_type));
    headers
}

fn response_parts(
    status: StatusCode,
    headers: HeaderMap,
) -> http::response::Parts {
    let mut response = http::Response::new(());
    *response.status_mut() = status;
    *response.headers_mut() = headers;
    response.into_parts().0
}

fn ready<F: Future>(future: F) -> F::Output {
    let mut context = Context::from_waker(Waker::noop());
    match pin!(future).poll(&mut context) {
        Poll::Ready(result) => result,
        Poll::Pending => panic!("unexpected asynchronous I/O"),
    }
}

async fn unread<B>(_: B) -> Result<Bytes, Infallible> {
    panic!("must not read the body")
}

async fn read(bytes: Bytes) -> Result<Bytes, Infallible> {
    Ok(bytes)
}

#[test]
fn fallback_only_catches_unmatched_statuses() {
    let response = json::<u64>().with_status(StatusCode::OK).or(Fallback);
    let unknown = response
        .select(&response_parts(StatusCode::FORBIDDEN, HeaderMap::new()));
    assert_eq!(
        ready(unknown.decode((), unread)).unwrap(),
        Err(StatusCode::FORBIDDEN)
    );
    let bad_type =
        response.select(&response_parts(StatusCode::OK, HeaderMap::new()));
    assert!(matches!(
        ready(bad_type.decode((), unread)),
        Err(DecodeError::MediaType)
    ));
    let malformed =
        response.select(&response_parts(StatusCode::OK, headers(JSON)));
    assert!(matches!(
        ready(malformed.decode(Bytes::new(), read)),
        Err(DecodeError::Invalid(_))
    ));
}

#[test]
fn ambiguous_and_disjoint_sums() {
    let either = json::<u32>().or(json::<String>());
    let number = Bytes::from_static(b"7");
    let plan = either.select(&headers(JSON));
    assert_eq!(ready(plan.decode(number.clone(), read)).unwrap(), Ok(7));

    let ambiguous = either.or(json::<u64>());
    let plan = ambiguous.select(&headers(JSON));
    assert!(matches!(
        ready(plan.decode(number, read)),
        Err(DecodeError::Ambiguous)
    ));

    let streams = stream::<()>(NAR).or(stream::<()>(NAR));
    let plan = streams.select(&headers(NAR));
    assert!(matches!(
        ready(plan.decode((), unread)),
        Err(DecodeError::Ambiguous)
    ));

    let mixed = stream::<Bytes>(NAR).or(binary(NAR));
    let plan = mixed.select(&headers(NAR));
    assert!(matches!(
        ready(plan.decode(Bytes::new(), unread)),
        Err(DecodeError::Ambiguous)
    ));
}

#[test]
fn write_only_updates_the_content_type() {
    let mut headers = headers(JSON);
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("public"));
    let body = sub60_endpoint::Content { media_type: NAR, value: 42 };
    assert_eq!(write(&mut headers, Some(body)), Some(42));
    assert_eq!(headers[header::CONTENT_TYPE], NAR);
    assert_eq!(headers[header::CACHE_CONTROL], "public");
    assert_eq!(write::<()>(&mut headers, None), None);
    assert!(!headers.contains_key(header::CONTENT_TYPE));
    assert_eq!(headers[header::CACHE_CONTROL], "public");
}

#[test]
fn media_type_matching_ignores_parameters() {
    let formats = binary("application/pdf")
        .or(text::<String>("text/plain; charset=utf-8"));
    let bytes = Bytes::from_static(b"%PDF");
    let plan = formats.select(&headers("application/pdf"));
    assert_eq!(ready(plan.decode(bytes.clone(), read)).unwrap(), Ok(bytes));
    let plan = formats.select(&headers("text/plain"));
    assert_eq!(
        ready(plan.decode(Bytes::from_static(b"hash"), read)).unwrap(),
        Err("hash".to_owned())
    );
}

#[test]
fn read_failure_is_terminal() {
    let cases = json::<u32>()
        .or(json::<String>())
        .with_status(StatusCode::OK)
        .or(Fallback);
    let plan = cases.select(&response_parts(StatusCode::OK, headers(JSON)));
    let result = ready(plan.decode((), |()| async { Err(core::fmt::Error) }));
    assert!(matches!(result, Err(DecodeError::Read(_))));
}

#[test]
fn empty_and_zero_length_content_are_distinct() {
    let optional = ().or(stream::<Bytes>(NAR));
    let absent = optional.select(&HeaderMap::new());
    assert_eq!(ready(absent.decode(Bytes::new(), read)).unwrap(), Ok(()));
    let present = optional.select(&headers(NAR));
    assert_eq!(
        ready(present.decode(Bytes::new(), unread)).unwrap(),
        Err(Bytes::new())
    );
    let invalid = optional.select(&HeaderMap::new());
    assert!(matches!(
        ready(invalid.decode(Bytes::from_static(b"x"), read)),
        Err(DecodeError::Invalid(_))
    ));
}

#[test]
fn selection_is_associative_even_when_weaker_matches_tie() {
    let s = StatusCode::OK;
    let a = ().with_status(s);
    let b = ().with_status(s);
    let c = stream::<Bytes>(NAR).with_status(s);
    let left = a.or(b).or(c);
    let right = ()
        .with_status(s)
        .or(().with_status(s).or(stream::<Bytes>(NAR).with_status(s)));
    let body = Bytes::from_static(b"nar");
    let first = left.select(&response_parts(s, headers(NAR)));
    let second = right.select(&response_parts(s, headers(NAR)));
    assert_eq!(
        ready(first.decode(body.clone(), unread)).unwrap(),
        Err(body.clone())
    );
    assert_eq!(
        ready(second.decode(body.clone(), unread)).unwrap(),
        Err(Err(body))
    );

    let explicit = Fallback.or(Fallback).or(json::<u64>().with_status(s));
    let plan = explicit.select(&response_parts(s, headers(JSON)));
    assert_eq!(
        ready(plan.decode(Bytes::from_static(b"1"), read)).unwrap(),
        Err(1)
    );
}

#[cfg(feature = "axum")]
#[test]
fn axum_extracts_derived_paths_and_encodes_responses() {
    #[derive(sub60_endpoint::PathParams)]
    #[route("/{id}")]
    struct Path {
        id: u32,
    }

    fn extractor<T: axum::extract::FromRequestParts<()>>() {}
    extractor::<Path>();
    let response =
        sub60_endpoint::axum::into_response(sub60_endpoint::NoContent);
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}
