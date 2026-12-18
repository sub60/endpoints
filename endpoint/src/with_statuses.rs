use http::StatusCode;

use crate::{Case, Described, Either, Map, Representation, WithStatus};

#[diagnostic::on_unimplemented(
    message = "the response statuses do not match the body alternatives",
    note = "use a single StatusCode for a body or a pair for the branches of \
            Either"
)]
pub trait WithStatuses<Codes>: Representation<Case = Case> {
    type Output: Representation<Value = Self::Value, Case = WithStatus<Case>>;

    fn with_statuses(self, codes: Codes) -> Self::Output;
}

impl<R: Representation<Case = Case>> WithStatuses<StatusCode> for R {
    type Output = WithStatus<R>;

    fn with_statuses(self, status: StatusCode) -> Self::Output {
        self.with_status(status)
    }
}

impl<A, B, L: WithStatuses<A>, R: WithStatuses<B>> WithStatuses<(A, B)>
    for Either<L, R>
{
    type Output = Either<L::Output, R::Output>;

    fn with_statuses(self, (left, right): (A, B)) -> Self::Output {
        self.0.with_statuses(left).or(self.1.with_statuses(right))
    }
}

impl<A, B, R: WithStatuses<(A, B)>, T> WithStatuses<(A, B)> for Map<R, T> {
    type Output = Map<R::Output, T>;

    fn with_statuses(self, codes: (A, B)) -> Self::Output {
        self.inner.with_statuses(codes).imap(self.from, self.into)
    }
}

impl<A, B, R: WithStatuses<(A, B)>> WithStatuses<(A, B)> for Described<R> {
    type Output = Described<R::Output>;

    fn with_statuses(self, codes: (A, B)) -> Self::Output {
        self.inner.with_statuses(codes).described(self.description)
    }
}
