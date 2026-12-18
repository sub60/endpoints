pub use sub60_endpoint_macros::Body;

use crate::{Case, Either, Representation};

/// Defines how a value is represented in an HTTP body.
pub trait Body: Sized {
    type Repr: Representation<Value = Self, Case = Case>;

    fn body_repr() -> Self::Repr;
}

impl Body for () {
    type Repr = Self;

    fn body_repr() -> Self::Repr {}
}

impl<T: Body, E: Body> Body for Result<T, E> {
    type Repr = Either<T::Repr, E::Repr>;

    fn body_repr() -> Self::Repr {
        T::body_repr().or(E::body_repr())
    }
}
