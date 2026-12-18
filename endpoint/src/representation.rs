use http::StatusCode;
use schemars::SchemaGenerator;

use crate::{Described, Either, Map, WithStatus};

/// Describes the media types and schemas of a body or response.
pub trait Representation: Sized {
    type Value;
    type Case: AsMut<Case>;

    fn described(self, description: &'static str) -> Described<Self> {
        Described { inner: self, description }
    }

    fn imap<T>(
        self,
        from: fn(Self::Value) -> T,
        into: fn(T) -> Self::Value,
    ) -> Map<Self, T> {
        Map { inner: self, from, into }
    }

    fn or<R: Representation<Case = Self::Case>>(
        self,
        other: R,
    ) -> Either<Self, R> {
        Either(self, other)
    }

    fn visit(
        &self,
        generator: &mut SchemaGenerator,
        visit: &mut dyn FnMut(Self::Case),
    );

    fn with_status(self, status: StatusCode) -> WithStatus<Self>
    where
        Self: Representation<Case = Case>,
    {
        WithStatus { body: self, status }
    }
}

#[derive(Debug)]
pub struct Case {
    pub description: Option<&'static str>,
    pub content: Option<Content<schemars::Schema>>,
}

impl AsMut<Self> for Case {
    fn as_mut(&mut self) -> &mut Self {
        self
    }
}

#[derive(Debug, PartialEq)]
pub struct Content<T> {
    pub media_type: &'static str,
    pub value: T,
}
