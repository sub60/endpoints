use http::StatusCode;

use crate::{
    Case,
    Either,
    Fallback,
    Representation,
    Status,
    WithStatus,
    WithStatuses,
};

pub trait Response: Sized {
    type Repr: Representation<Value = Self, Case = WithStatus<Case>>;

    fn response_repr() -> Self::Repr;
}

impl<T: Status> Response for T {
    type Repr = <T::Repr as WithStatuses<T::Codes>>::Output;

    fn response_repr() -> Self::Repr {
        T::body_repr().with_statuses(T::statuses())
    }
}

impl Response for StatusCode {
    type Repr = Fallback;

    fn response_repr() -> Fallback {
        Fallback
    }
}

impl<T: Response, E: Response> Response for Result<T, E> {
    type Repr = Either<T::Repr, E::Repr>;

    fn response_repr() -> Self::Repr {
        T::response_repr().or(E::response_repr())
    }
}

#[derive(
    Debug, Copy, Clone, PartialEq, Eq, Hash, crate::Body, crate::Status,
)]
#[status(StatusCode::NO_CONTENT)]
pub struct NoContent;
