use bytes::Bytes;
use schemars::JsonSchema;

use crate::{Case, ErrorBody, Formatted, Representation};

pub trait Format<T, Context = &'static str> {
    type Repr: Representation<Value = T, Case = Case>;

    fn body(self, context: Context) -> Self::Repr;
}

pub struct UnitVariant<E> {
    pub name: &'static str,
    pub construct: fn() -> E,
}

pub struct Binary(pub &'static str);
pub struct Json;
pub struct JsonError;
pub struct Stream(pub &'static str);
pub struct Text(pub &'static str);

impl Format<Bytes> for Binary {
    type Repr = Self;

    fn body(self, _: &'static str) -> Self::Repr {
        self
    }
}

impl<T: JsonSchema, C> Format<T, C> for Json {
    type Repr = Formatted<T, Self>;

    fn body(self, _: C) -> Self::Repr {
        Formatted::new(self)
    }
}

impl<T: JsonSchema> Format<T> for JsonError {
    type Repr = ErrorBody<T>;

    fn body(self, name: &'static str) -> Self::Repr {
        crate::json_error(name)
    }
}

impl<E> Format<(), UnitVariant<E>> for JsonError {
    type Repr = ErrorBody<(), fn() -> E>;

    fn body(self, unit: UnitVariant<E>) -> Self::Repr {
        crate::unit_error(unit.name, unit.construct)
    }
}

impl<B> Format<B> for Stream {
    type Repr = Formatted<B, Self>;

    fn body(self, _: &'static str) -> Self::Repr {
        Formatted::new(self)
    }
}

impl<T> Format<T> for Text {
    type Repr = Formatted<T, Self>;

    fn body(self, _: &'static str) -> Self::Repr {
        Formatted::new(self)
    }
}
