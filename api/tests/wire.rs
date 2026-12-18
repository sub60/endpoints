use core::convert::Infallible;
use core::future::ready;
use core::pin::pin;
use core::task::{Context, Poll, Waker};

use bytes::Bytes;
use http::{StatusCode, header};
use sub60_endpoint::{Decode, Encode, Endpoint, Response};
use sub60_endpoints_api::{token_create, user_delete};

fn decode<R: Response<Repr: Decode<Bytes, Head = http::response::Parts>>>(
    parts: &http::response::Parts,
    body: Bytes,
) -> R {
    let decoder = R::response_repr().select(parts);
    let mut decoded =
        pin!(decoder.decode(body, |bytes| ready(Ok::<_, Infallible>(bytes))));
    match decoded.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value.expect("response decodes"),
        Poll::Pending => panic!("the body is already buffered"),
    }
}

#[test]
fn token_errors_share_a_status_but_round_trip_separately() {
    use token_create::Error;

    type Reply = <token_create::Endpoint as Endpoint>::Response;
    let responses = Reply::response_repr();
    for (error, code) in [
        (Error::NotAPersonalAccount, "not_a_personal_account"),
        (Error::ExpiresInThePast, "expires_in_the_past"),
    ] {
        let message = error.to_string();
        let response: http::Response<Option<Bytes>> =
            responses.encode_response(Err(error));
        let (parts, body) = response.into_parts();
        assert_eq!(parts.status, StatusCode::BAD_REQUEST);
        assert_eq!(parts.headers[header::CONTENT_TYPE], "application/json");
        let body = body.expect("JSON error");
        let json: serde_json::Value =
            serde_json::from_slice(&body).expect("JSON");
        assert_eq!(json, serde_json::json!({"code": code, "message": message}));
        let decoded = decode::<Reply>(&parts, body).unwrap_err();
        assert_eq!(decoded.to_string(), message);
    }
}

#[test]
fn delegated_errors_keep_their_wire_code() {
    type Reply = <user_delete::Endpoint as Endpoint>::Response;
    let accounts = user_delete::OwnedAccounts { accounts: Vec::new() };
    let error = user_delete::Error::LastOwner(accounts.clone());
    let response: http::Response<Option<Bytes>> =
        Reply::response_repr().encode_response(Err(error));
    let (parts, body) = response.into_parts();
    assert_eq!(parts.status, StatusCode::CONFLICT);
    let body = body.expect("error body");
    let json: serde_json::Value = serde_json::from_slice(&body).expect("JSON");
    assert_eq!(json["code"], "last_owner");
    assert_eq!(json["accounts"], serde_json::json!([]));
    let Err(user_delete::Error::LastOwner(decoded)) =
        decode::<Reply>(&parts, body)
    else {
        panic!("expected the last_owner error");
    };
    assert_eq!(decoded, accounts);
}
