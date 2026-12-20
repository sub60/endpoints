mod common;

use core::fmt::Debug;

use bytes::Bytes;
use common::{JSON, cases, content, decode, json};
use http::HeaderMap;
use sub60_endpoint::format::{Format, Json, Text, UnitVariant};
use sub60_endpoint::{
    Body,
    Decode,
    DecodeError,
    Encode,
    EncodedBody,
    Formatted,
    write,
};

fn assert_body<T>(value: T, expected: EncodedBody<Bytes>)
where
    T: Body + Clone + Debug + PartialEq,
    T::Repr: Encode<Bytes, Output = EncodedBody<Bytes>>
        + Decode<Bytes, Head = HeaderMap>,
{
    let repr = T::body_repr();
    let body = repr.encode(value.clone());
    assert_eq!(body, expected);
    let mut headers = HeaderMap::new();
    let bytes = write(&mut headers, body).unwrap_or_default();
    assert_eq!(
        decode(repr.select(&headers), bytes).expect("body decodes"),
        value
    );
}

#[test]
fn variant_formats_apply_to_the_payload() {
    #[derive(Debug, Clone, PartialEq, Body)]
    #[body(Json)]
    enum Value {
        Number(u32),
        Text(String),
        Null,
    }

    assert_body(Value::Number(1), json("1"));
    assert_body(Value::Text("john".to_owned()), json(r#""john""#));
    assert_body(Value::Null, json("null"));

    let mut headers = HeaderMap::new();
    let bytes = write(&mut headers, json("true")).unwrap();
    assert!(matches!(
        decode(Value::body_repr().select(&headers), bytes),
        Err(DecodeError::Invalid(_))
    ));
}

#[test]
fn a_decode_only_body_requires_its_content_type() {
    #[derive(serde::Deserialize, schemars::JsonSchema, Body)]
    #[body(Json)]
    struct SignIn {
        name: String,
    }

    let repr = SignIn::body_repr();
    let mut headers = HeaderMap::new();
    let bytes = write(&mut headers, json(r#"{"name":"john"}"#)).unwrap();
    assert!(matches!(
        decode(repr.select(&HeaderMap::new()), bytes.clone()),
        Err(DecodeError::MediaType)
    ));
    assert_eq!(decode(repr.select(&headers), bytes).unwrap().name, "john");
}

#[test]
fn unannotated_variants_inherit_the_payload_body() {
    #[derive(
        Debug,
        Clone,
        PartialEq,
        serde::Serialize,
        serde::Deserialize,
        schemars::JsonSchema,
        Body,
    )]
    #[body(Json)]
    #[doc = "A new name."]
    struct Rename {
        name: String,
    }

    #[derive(Debug, Clone, PartialEq, Body)]
    enum Patch {
        Rename(Rename),
        #[doc = "The name is cleared."]
        Clear,
    }

    assert_body(
        Patch::Rename(Rename { name: "john".to_owned() }),
        json(r#"{"name":"john"}"#),
    );
    assert_body(Patch::Clear, None);

    let [rename, clear] = cases(Patch::body_repr()).try_into().unwrap();
    assert_eq!(rename.description, Some("A new name."));
    assert_eq!(rename.content.unwrap().media_type, JSON);
    assert_eq!(clear.description, Some("The name is cleared."));
    assert!(clear.content.is_none());

    #[derive(Body)]
    enum Described {
        #[doc = "The name to use from now on."]
        Rename(Rename),
    }

    assert_eq!(
        cases(Described::body_repr())[0].description,
        Some("The name to use from now on.")
    );
}

#[test]
fn custom_body_expressions_are_resolved_in_the_callers_scope() {
    struct Decimal(&'static str);

    impl Format<u32> for Decimal {
        type Repr = Formatted<u32, Text>;

        fn body(self, _: &'static str) -> Self::Repr {
            sub60_endpoint::text(self.0)
        }
    }

    const PLAIN: &str = "text/plain";

    #[derive(Debug, Clone, PartialEq, Body)]
    #[body(Decimal(PLAIN))]
    struct Count(u32);

    #[derive(Debug, Clone, PartialEq, Body)]
    #[body({ let media = PLAIN; Decimal(media) } => Decimal)]
    struct Size(u32);

    assert_body(Count(7), content(PLAIN, "7"));
    assert_body(Size(7), content(PLAIN, "7"));
    assert_eq!(
        cases(Size::body_repr())[0].content.as_ref().unwrap().media_type,
        PLAIN
    );
}

#[test]
fn custom_format_receives_the_unit_variant_and_its_name() {
    struct Problem;

    impl<E> Format<(), UnitVariant<E>> for Problem {
        type Repr = sub60_endpoint::ErrorBody<(), fn() -> E>;

        fn body(self, variant: UnitVariant<E>) -> Self::Repr {
            sub60_endpoint::unit_error(variant.name, variant.construct)
        }
    }

    #[derive(Debug, Clone, PartialEq, Body, derive_more::Display)]
    enum Error {
        #[body(Problem, name = "taken")]
        #[display("name \"foo\" is taken")]
        NameTaken,
    }

    assert_body(
        Error::NameTaken,
        json(r#"{"code":"taken","message":"name \"foo\" is taken"}"#),
    );
}
