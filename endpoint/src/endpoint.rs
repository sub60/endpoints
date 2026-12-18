use http::Method;

use crate::{Body, Head, PathParams, Response};

pub trait Endpoint {
    const AUTH_SCHEME: AuthScheme = AuthScheme::Bearer;
    const METHOD: Method;
    const PATH: &'static str = <<Self::Head as Head>::Path as PathParams>::PATH;

    type Head: Head;
    type Body: Body;
    type Response: Response;
}

pub trait EndpointVisitor {
    fn visit<E: Endpoint>(&mut self);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthScheme {
    Basic,
    Bearer,
}
