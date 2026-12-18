use proc_macro2::TokenStream;
use quote::quote;
use syn::{Attribute, Fields};

pub(crate) fn attribute<'a>(
    attrs: &'a [Attribute],
    name: &str,
) -> syn::Result<Option<&'a Attribute>> {
    let mut found = attrs.iter().filter(|a| a.path().is_ident(name));
    let first = found.next();
    if let Some(duplicate) = found.next() {
        return Err(syn::Error::new_spanned(
            duplicate,
            format!("duplicate #[{name}] attribute"),
        ));
    }
    Ok(first)
}

pub(crate) fn payload(fields: &Fields) -> syn::Result<TokenStream> {
    match fields {
        Fields::Unit => Ok(quote!(())),
        Fields::Unnamed(fields) if fields.unnamed.len() == 1 => {
            let ty = &fields.unnamed[0].ty;
            Ok(quote!(#ty))
        },
        _ => Err(syn::Error::new_spanned(
            fields,
            "expected a unit or a single unnamed payload",
        )),
    }
}

// The body and status derives must split the variants at the same index.
pub(crate) fn split_alternatives<T>(items: &[T]) -> (&[T], &[T]) {
    items.split_at(items.len() / 2)
}
