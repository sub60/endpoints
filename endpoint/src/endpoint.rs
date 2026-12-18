use http::Method;

use crate::{Body, Head, PathParams, Response};

pub trait Endpoint {
    const METHOD: Method;
    const PATH: &'static str = <<Self::Head as Head>::Path as PathParams>::PATH;

    type Head: Head;
    type Body: Body;
    type Response: Response;
}

pub trait EndpointVisitor {
    fn visit<E: Endpoint>(&mut self);
}
