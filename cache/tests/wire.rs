use core::convert::Infallible;
use core::pin::pin;
use core::task::{Context, Poll, Waker};

use bytes::Bytes;
use http::{HeaderMap, Request, StatusCode, header};
use sub60_endpoint::{
    Body,
    Decode,
    Encode,
    EncodedResponse,
    Endpoint,
    PathParams,
    PathParamsError,
    Representation,
    Response,
    decode_head,
};
use sub60_endpoints_cache::{
    CachePath,
    missing_narinfos,
    nar_get,
    nar_put,
    narinfo_get,
    nix_cache_info,
};

const NAR: &str = "application/x-nix-nar";

fn ready<F: Future>(future: F) -> F::Output {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(result) => result,
        Poll::Pending => panic!("unexpected asynchronous I/O"),
    }
}

async fn unread<B>(_: B) -> Result<Bytes, Infallible> {
    panic!("the NAR was buffered")
}

fn handle<E, B>(
    request: Request<B>,
    read: impl AsyncFnOnce(Request<B>) -> Result<Bytes, Infallible>,
    handler: impl FnOnce(E::Body) -> E::Response,
) -> http::Response<Option<Bytes>>
where
    E: Endpoint,
    <E::Body as Body>::Repr: Decode<Request<B>, Head = HeaderMap>,
    <E::Response as Response>::Repr:
        Encode<Bytes, Output = EncodedResponse<Bytes>>,
{
    let decoder = E::Body::body_repr().select(request.headers());
    let body = ready(decoder.decode(request, |req| read(req)))
        .expect("request decodes");
    E::Response::response_repr().encode_response(handler(body))
}

#[test]
fn cache_path_rejects_an_empty_cache_name() {
    assert_eq!(CachePath::PATH, "/{account}/{cache}");
    let mut params = [("account", "acme"), ("cache", "")].into_iter();
    assert!(matches!(
        CachePath::parse(&mut params),
        Err(PathParamsError::Invalid { name: "cache", .. })
    ));
}

#[test]
fn nar_upload_and_download_pass_the_same_stream_through() {
    let mut bytes = [0; 4];
    let request = Request::builder()
        .method(nar_put::Endpoint::<()>::METHOD)
        .header(header::CONTENT_LENGTH, "4294967296")
        .header(header::CONTENT_TYPE, NAR)
        .body(&mut bytes[..])
        .unwrap();
    let (parts, body) = request.into_parts();
    let mut params = [
        ("account", "acme"),
        ("cache", "cache"),
        (
            "nar_file_name",
            "0000000000000000000000000000000000000000000000000000.nar",
        ),
    ]
    .into_iter();
    let head = decode_head::<<nar_put::Endpoint as Endpoint>::Head>(
        &mut params,
        &parts,
    )
    .unwrap();
    assert_eq!(head.cache.to_path(), "/acme/cache");

    type Put<'a> = nar_put::Endpoint<Request<&'a mut [u8]>>;
    let request = Request::from_parts(parts, body);
    let upload = handle::<Put, _>(request, unread, |nar| {
        assert_eq!(nar.0.headers()[header::CONTENT_LENGTH], "4294967296");
        let responses =
            <nar_get::Endpoint<_> as Endpoint>::Response::response_repr();
        let (parts, stream) = responses
            .encode_response(Ok(nar_get::Response::Found(nar)))
            .into_parts();
        assert_eq!(parts.status, StatusCode::OK);
        assert_eq!(parts.headers[header::CONTENT_TYPE], NAR);
        let decoder = responses.select(&parts);
        let Ok(nar_get::Response::Found(nar)) =
            ready(decoder.decode(stream.unwrap(), unread)).unwrap()
        else {
            panic!("expected a NAR");
        };
        nar.0.into_body()[0] = 42;
        Ok(nar_put::Response::Created)
    });
    assert_eq!(upload.status(), StatusCode::CREATED);
    assert_eq!(bytes[0], 42);
}

#[test]
fn missing_narinfos_buffers_the_request() {
    let hashes = Bytes::from_static(b"0123456789abcdfghijklmnpqrsvwxyz\n");
    let request = Request::builder()
        .header(header::CONTENT_TYPE, "text/plain")
        .body(hashes.clone())
        .unwrap();
    let response = handle::<missing_narinfos::Endpoint, _>(
        request,
        async |req| Ok(req.into_body()),
        |body| Ok(missing_narinfos::Response(body.0)),
    );
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers()[header::CONTENT_TYPE],
        "text/plain; charset=utf-8"
    );
    assert_eq!(response.into_body(), Some(hashes));
}

#[test]
fn status_distinguishes_empty_responses() {
    fn check<R>(value: R, status: StatusCode)
    where
        R: Response + Clone + core::fmt::Debug + PartialEq,
        R::Repr: Encode<Bytes, Output = EncodedResponse<Bytes>>
            + Decode<Bytes, Head = http::response::Parts>,
    {
        let responses = R::response_repr();
        let (parts, body) =
            responses.encode_response(value.clone()).into_parts();
        assert_eq!(parts.status, status);
        assert!(body.is_none());
        assert!(!parts.headers.contains_key(header::CONTENT_TYPE));
        let decoder = responses.select(&parts);
        let decoded = ready(decoder.decode(Bytes::new(), |bytes| async {
            Ok::<_, Infallible>(bytes)
        }));
        assert_eq!(decoded.expect("empty response decodes"), value);
    }
    type Put = <nar_put::Endpoint as Endpoint>::Response;
    check(Put::Ok(nar_put::Response::Created), StatusCode::CREATED);
    check(Put::Ok(nar_put::Response::AlreadyExists), StatusCode::NO_CONTENT);
    check(
        Ok::<_, StatusCode>(nar_get::Response::<Bytes>::NotFound),
        StatusCode::NOT_FOUND,
    );
}

#[test]
fn nar_get_advertises_only_the_success_body() {
    let responses = <nar_get::Endpoint as Endpoint>::Response::response_repr();
    let mut cases = Vec::new();
    responses.visit(&mut schemars::SchemaGenerator::default(), &mut |case| {
        cases.push((case.status, case.body.content.map(|c| c.media_type)));
    });
    assert_eq!(
        cases,
        [(StatusCode::OK, Some(NAR)), (StatusCode::NOT_FOUND, None)]
    );
}

#[test]
fn cache_text_formats() {
    fn round_trips<T: Body<Repr: Encode<Bytes> + Decode<Bytes>>>() {}
    round_trips::<narinfo_get::NarInfoBody>();
    let cache = nix_cache_info::Response(nix_types::NixCacheInfo {
        store_dir: "/nix/store".into(),
        want_mass_query: true,
        priority: 5,
    });
    let response: http::Response<Option<Bytes>> =
        nix_cache_info::Response::response_repr().encode_response(cache);
    assert_eq!(
        response.headers()[header::CONTENT_TYPE],
        "text/x-nix-cache-info"
    );
}
