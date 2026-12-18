use http::{HeaderMap, StatusCode};
use schemars::SchemaGenerator;

use crate::decoder::Kind;
use crate::{
    Case,
    Decode,
    Decoder,
    Encode,
    EncodedBody,
    Input,
    Parse,
    Representation,
};

pub struct Described<R> {
    pub(crate) inner: R,
    pub(crate) description: &'static str,
}

impl<R: Representation> Representation for Described<R> {
    type Value = R::Value;
    type Case = R::Case;

    fn visit(
        &self,
        generator: &mut SchemaGenerator,
        visit: &mut dyn FnMut(Self::Case),
    ) {
        self.inner.visit(generator, &mut |mut case| {
            case.as_mut().description = Some(self.description);
            visit(case);
        });
    }
}

impl<B, R: Encode<B>> Encode<B> for Described<R> {
    type Output = R::Output;

    fn encode(&self, value: Self::Value) -> Self::Output {
        self.inner.encode(value)
    }
}

impl<B, R: Decode<B>> Decode<B> for Described<R> {
    type Head = R::Head;

    fn select(
        &self,
        head: &Self::Head,
    ) -> Decoder<impl Parse<B, Self::Value> + use<B, R>> {
        self.inner.select(head)
    }
}

pub struct Either<L, R>(pub(crate) L, pub(crate) R);

impl<L: Representation, R: Representation<Case = L::Case>> Representation
    for Either<L, R>
{
    type Value = Result<L::Value, R::Value>;
    type Case = L::Case;

    fn visit(
        &self,
        generator: &mut SchemaGenerator,
        visit: &mut dyn FnMut(Self::Case),
    ) {
        self.0.visit(generator, visit);
        self.1.visit(generator, visit);
    }
}

impl<B, L: Encode<B>, R: Encode<B, Case = L::Case, Output = L::Output>>
    Encode<B> for Either<L, R>
{
    type Output = R::Output;

    fn encode(&self, value: Self::Value) -> Self::Output {
        match value {
            Ok(value) => self.0.encode(value),
            Err(value) => self.1.encode(value),
        }
    }
}

impl<B, L, R> Decode<B> for Either<L, R>
where
    L: Decode<B>,
    R: Decode<B, Case = L::Case, Head = L::Head>,
{
    type Head = R::Head;

    fn select(
        &self,
        head: &Self::Head,
    ) -> Decoder<impl Parse<B, Self::Value> + use<B, L, R>> {
        self.0.select(head).map(Ok).or(self.1.select(head).map(Err))
    }
}

pub struct Map<R: Representation, T> {
    pub(crate) inner: R,
    pub(crate) from: fn(R::Value) -> T,
    pub(crate) into: fn(T) -> R::Value,
}

impl<R: Representation, T> Representation for Map<R, T> {
    type Value = T;
    type Case = R::Case;

    fn visit(
        &self,
        generator: &mut SchemaGenerator,
        visit: &mut dyn FnMut(Self::Case),
    ) {
        self.inner.visit(generator, visit);
    }
}

impl<B, R: Encode<B>, T> Encode<B> for Map<R, T> {
    type Output = R::Output;

    fn encode(&self, value: T) -> Self::Output {
        self.inner.encode((self.into)(value))
    }
}

impl<B, R: Decode<B>, T> Decode<B> for Map<R, T> {
    type Head = R::Head;

    fn select(
        &self,
        head: &Self::Head,
    ) -> Decoder<impl Parse<B, T> + use<B, R, T>> {
        self.inner.select(head).map(self.from)
    }
}

pub struct WithStatus<R> {
    pub body: R,
    pub status: StatusCode,
}

impl AsMut<Case> for WithStatus<Case> {
    fn as_mut(&mut self) -> &mut Case {
        &mut self.body
    }
}

impl<R: Representation<Case = Case>> Representation for WithStatus<R> {
    type Value = R::Value;
    type Case = WithStatus<Case>;

    fn visit(
        &self,
        generator: &mut SchemaGenerator,
        visit: &mut dyn FnMut(Self::Case),
    ) {
        self.body.visit(generator, &mut |body| {
            visit(WithStatus { status: self.status, body })
        });
    }
}

impl<B, R: Encode<B, Case = Case, Output = EncodedBody<B>>> Encode<B>
    for WithStatus<R>
{
    type Output = WithStatus<R::Output>;

    fn encode(&self, value: Self::Value) -> Self::Output {
        WithStatus { status: self.status, body: self.body.encode(value) }
    }
}

impl<B, R: Decode<B, Case = Case, Head = HeaderMap>> Decode<B>
    for WithStatus<R>
{
    type Head = http::response::Parts;

    fn select(
        &self,
        parts: &Self::Head,
    ) -> Decoder<impl Parse<B, Self::Value> + use<B, R>> {
        let status = parts.status;
        let selected =
            (status == self.status).then(|| self.body.select(&parts.headers));
        let kind = selected.as_ref().map_or(Kind::Unknown(status), |d| d.kind);
        let parse = selected.map(|d| d.parse);
        Decoder {
            kind,
            parse: move |input: Input<'_, B>| {
                let Some(parse) = parse else { unreachable!() };
                parse(input)
            },
        }
    }
}
