mod common;

use core::fmt::Debug;

use bytes::Bytes;
use common::{JSON, cases, content, decode, json};
use http::response::Parts;
use http::{HeaderMap, StatusCode};
use sub60_endpoint::format::{Json, JsonError, Text};
use sub60_endpoint::{
    Body,
    Decode,
    DecodeError,
    Encode,
    EncodedBody,
    EncodedResponse,
    Representation,
    Response,
    Status,
    error,
    write,
};

#[derive(Debug, Clone, PartialEq, Body, Status)]
#[body(Json)]
enum PutResponse {
    #[doc = " The value was created."]
    #[doc = ""]
    #[doc = " It's new."]
    #[status(StatusCode::CREATED)]
    Created(u32),
    #[status(StatusCode::OK)]
    Replaced(u32),
}

#[derive(Debug, Clone, PartialEq, derive_more::Display, Body, Status)]
enum Error {
    #[display("the name is taken")]
    #[body(JsonError)]
    #[status(StatusCode::CONFLICT)]
    NameTaken,

    #[display("{_0}")]
    #[body(JsonError)]
    #[status(StatusCode::CONFLICT)]
    Conflict(Existing),

    #[display("{_0}")]
    Internal(error::Internal),
}

#[derive(
    Debug,
    Clone,
    PartialEq,
    derive_more::Display,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    Body,
    Status,
)]
#[body(Json)]
#[status(StatusCode::OK)]
#[display("the value conflicts with {id}")]
struct Existing {
    id: u32,
}

fn decode_response<R: Response<Repr: Decode<Bytes, Head = Parts>>>(
    status: StatusCode,
    body: EncodedBody<Bytes>,
) -> Result<R, DecodeError> {
    let (mut parts, ()) = http::Response::new(()).into_parts();
    parts.status = status;
    let bytes = write(&mut parts.headers, body).unwrap_or_default();
    decode(R::response_repr().select(&parts), bytes)
}

fn assert_response<R>(
    value: R,
    status: StatusCode,
    expected: EncodedBody<Bytes>,
) where
    R: Response + Clone + Debug + PartialEq,
    R::Repr: Encode<Bytes, Output = EncodedResponse<Bytes>>
        + Decode<Bytes, Head = Parts>,
{
    let encoded = R::response_repr().encode(value.clone());
    assert_eq!(encoded.status, status);
    assert_eq!(encoded.body, expected);
    assert_eq!(
        decode_response::<R>(status, encoded.body).expect("response decodes"),
        value
    );
}

#[test]
fn unit_struct_response_has_no_body() {
    use sub60_endpoint::NoContent;
    assert_response(NoContent, StatusCode::NO_CONTENT, None);
    let cases = cases(NoContent::response_repr().described("Deleted."));
    assert_eq!(cases[0].body.description, Some("Deleted."));
    assert!(cases[0].body.content.is_none());
    assert!(matches!(
        decode_response::<NoContent>(StatusCode::NO_CONTENT, json("{}")),
        Err(DecodeError::Invalid(_))
    ));
}

#[test]
fn only_the_status_distinguishes_identical_bodies() {
    let mut headers = HeaderMap::new();
    let bytes = write(&mut headers, json("42")).unwrap();
    let body = PutResponse::body_repr();
    assert!(matches!(
        decode(body.select(&headers), bytes),
        Err(DecodeError::Ambiguous)
    ));

    for (value, status) in [
        (PutResponse::Created(42), StatusCode::CREATED),
        (PutResponse::Replaced(42), StatusCode::OK),
    ] {
        assert_eq!(Encode::<Bytes>::encode(&body, value.clone()), json("42"));
        assert_response(value, status, json("42"));
    }
}

#[test]
fn status_selects_the_format_before_decoding() {
    #[derive(Debug, Clone, PartialEq, Status, Body)]
    enum Reply {
        #[status(StatusCode::OK)]
        #[body(Json)]
        Number(u32),
        #[status(StatusCode::ACCEPTED)]
        #[body(Text("text/plain"))]
        Ticket(u32),
    }

    let accepted = StatusCode::ACCEPTED;
    assert_response(Reply::Number(7), StatusCode::OK, json("7"));
    assert_response(Reply::Ticket(7), accepted, content("text/plain", "7"));
    assert!(matches!(
        decode_response::<Reply>(accepted, json("7")),
        Err(DecodeError::MediaType)
    ));
}

#[test]
fn result_dispatches_by_status_then_error_code() {
    type Reply = Result<PutResponse, Error>;
    let conflict = StatusCode::CONFLICT;
    assert_response(
        Reply::Ok(PutResponse::Created(1)),
        StatusCode::CREATED,
        json("1"),
    );
    assert_response(
        Reply::Err(Error::NameTaken),
        conflict,
        json(r#"{"code":"name_taken","message":"the name is taken"}"#),
    );
    assert_response(
        Reply::Err(Error::Conflict(Existing { id: 1 })),
        conflict,
        json(
            r#"{"code":"conflict","id":1,"message":"the value conflicts with 1"}"#,
        ),
    );
    assert_response(
        Reply::Err(Error::Internal(error::Internal)),
        StatusCode::INTERNAL_SERVER_ERROR,
        json(
            r#"{"code":"internal","message":"the server failed to handle the request"}"#,
        ),
    );
    assert_eq!(
        decode_response::<Reply>(
            conflict,
            content(
                "application/json; charset=utf-8",
                r#"{"code":"name_taken","message":"-"}"#
            )
        )
        .unwrap(),
        Err(Error::NameTaken)
    );
}

#[test]
fn response_rejects_at_the_most_specific_matching_level() {
    let decode = decode_response::<Result<PutResponse, Error>>;
    let conflict = StatusCode::CONFLICT;
    assert!(matches!(
        decode(StatusCode::BAD_GATEWAY, json("1")),
        Err(DecodeError::Status(StatusCode::BAD_GATEWAY))
    ));
    assert!(matches!(
        decode(StatusCode::CREATED, None),
        Err(DecodeError::MediaType)
    ));
    assert!(matches!(
        decode(StatusCode::CREATED, json("true")),
        Err(DecodeError::Invalid(_))
    ));
    assert!(matches!(
        decode(conflict, json(r#"{"code":"internal"}"#)),
        Err(DecodeError::UnknownCode)
    ));
    assert!(matches!(
        decode(conflict, json(r#"{"code":"conflict","id":false}"#)),
        Err(DecodeError::Invalid(_))
    ));
}

#[test]
fn error_schemas_include_the_code_message_and_payload_fields() {
    let cases = cases(Result::<PutResponse, Error>::response_repr());
    let [created, replaced, taken, conflict, internal] = &cases[..] else {
        panic!("expected two successes and three errors")
    };
    assert_eq!(created.status, StatusCode::CREATED);
    assert_eq!(replaced.status, StatusCode::OK);
    assert_eq!(internal.status, StatusCode::INTERNAL_SERVER_ERROR);
    for (case, code) in [(taken, "name_taken"), (conflict, "conflict")] {
        assert_eq!(case.status, StatusCode::CONFLICT);
        let mut expected = serde_json::json!({
            "type": "object",
            "properties": {
                "code": { "type": "string", "const": code },
                "message": {
                    "description": "What went wrong, as a sentence for people.",
                    "type": "string",
                },
            },
            "required": ["code", "message"],
        });
        if code == "conflict" {
            expected["$ref"] = "#/$defs/Existing".into();
        }
        let content = case.body.content.as_ref().unwrap();
        assert_eq!(content.media_type, JSON);
        assert_eq!(content.value.as_value(), &expected);
    }
}

#[test]
fn delegated_errors_keep_their_explicit_code_and_payload() {
    #[derive(Debug, Clone, PartialEq, Body, Status)]
    enum Outer {
        Declined(error::DeclinedCharge),
    }

    let charge = error::DeclinedCharge { reason: "expired card".to_owned() };
    assert_response(
        Outer::Declined(charge),
        StatusCode::PAYMENT_REQUIRED,
        json(concat!(
            r#"{"code":"payment_failed","reason":"expired card","#,
            r#""message":"the payment failed: expired card"}"#,
        )),
    );
}

#[test]
fn delegated_responses_keep_their_statuses_and_descriptions() {
    #[derive(Debug, Clone, PartialEq, Body, Status)]
    enum Outer {
        Inner(PutResponse),
        #[body(Json)]
        #[status(StatusCode::ACCEPTED)]
        Queued(u32),
        #[doc = "The existing value."]
        Existing(Existing),
    }

    let cases = cases(Outer::response_repr());
    let descriptions = cases
        .iter()
        .map(|case| {
            assert_eq!(case.body.content.as_ref().unwrap().media_type, JSON);
            (case.status, case.body.description)
        })
        .collect::<Vec<_>>();
    assert_eq!(
        descriptions,
        [
            (StatusCode::CREATED, Some("The value was created.\n\nIt's new.")),
            (StatusCode::OK, None),
            (StatusCode::ACCEPTED, None),
            (StatusCode::OK, Some("The existing value.")),
        ]
    );
    assert_response(
        Outer::Inner(PutResponse::Created(2)),
        StatusCode::CREATED,
        json("2"),
    );
    assert_response(
        Outer::Inner(PutResponse::Replaced(3)),
        StatusCode::OK,
        json("3"),
    );
    assert_response(Outer::Queued(4), StatusCode::ACCEPTED, json("4"));
    let existing = r#"{"id":5}"#;
    assert_response(
        Outer::Existing(Existing { id: 5 }),
        StatusCode::OK,
        json(existing),
    );
    assert!(matches!(
        decode_response::<Existing>(StatusCode::CREATED, json(existing)),
        Err(DecodeError::Status(StatusCode::CREATED))
    ));
}

#[test]
fn status_can_wrap_a_body_defined_elsewhere() {
    #[derive(Debug, Clone, PartialEq, Body)]
    #[body(Json)]
    struct Count(u32);

    #[derive(Debug, Clone, PartialEq, Body, Status)]
    #[status(StatusCode::CREATED)]
    struct CreatedCount(Count);

    assert_response(CreatedCount(Count(7)), StatusCode::CREATED, json("7"));
}

#[test]
fn derived_status_uses_a_handwritten_body_even_for_unit_variants() {
    use sub60_endpoint::{Either, Formatted, Map};

    #[derive(Debug, Clone, PartialEq, Status)]
    enum Outcome {
        #[status(StatusCode::OK)]
        Acknowledged,
        #[status(StatusCode::NO_CONTENT)]
        Gone,
    }

    impl Body for Outcome {
        type Repr = Map<Either<Formatted<(), Json>, ()>, Self>;

        fn body_repr() -> Self::Repr {
            sub60_endpoint::json::<()>().or(()).imap(
                |v| match v {
                    Ok(()) => Self::Acknowledged,
                    Err(()) => Self::Gone,
                },
                |v| match v {
                    Self::Acknowledged => Ok(()),
                    Self::Gone => Err(()),
                },
            )
        }
    }

    assert_response(Outcome::Acknowledged, StatusCode::OK, json("null"));
    assert_response(Outcome::Gone, StatusCode::NO_CONTENT, None);
}

#[test]
fn handwritten_status_uses_the_derived_body_sum() {
    #[derive(Debug, Clone, PartialEq, Body)]
    #[body(Json)]
    enum Outcome {
        Created(u32),
        Existing(u32),
    }

    impl Status for Outcome {
        type Codes = (StatusCode, StatusCode);

        fn statuses() -> Self::Codes {
            (StatusCode::CREATED, StatusCode::OK)
        }
    }

    assert_response(Outcome::Created(42), StatusCode::CREATED, json("42"));
    assert_response(Outcome::Existing(42), StatusCode::OK, json("42"));
}

#[test]
fn one_status_can_label_an_entire_body_sum() {
    #[derive(Debug, Clone, PartialEq, Body, Status)]
    #[body(Json)]
    #[status(StatusCode::OK)]
    enum Outcome {
        Count(u32),
        Name(String),
    }

    assert_response(Outcome::Count(42), StatusCode::OK, json("42"));
    assert_response(
        Outcome::Name("abc".to_owned()),
        StatusCode::OK,
        json(r#""abc""#),
    );
}
