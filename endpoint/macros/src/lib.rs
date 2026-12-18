mod body;
mod common;
mod path_params;
mod status;

use proc_macro::TokenStream;
use syn::parse_macro_input;

#[proc_macro_derive(Body, attributes(body))]
pub fn body(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as syn::DeriveInput);
    body::expand(&input).unwrap_or_else(syn::Error::into_compile_error).into()
}

#[proc_macro_derive(PathParams, attributes(route))]
pub fn path_params(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as syn::DeriveInput);
    path_params::expand(input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

#[proc_macro_derive(Status, attributes(status))]
pub fn status(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as syn::DeriveInput);
    status::expand(&input).unwrap_or_else(syn::Error::into_compile_error).into()
}
