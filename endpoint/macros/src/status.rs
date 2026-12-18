use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::{Attribute, Data, DeriveInput, Expr, Fields};

use crate::common::{attribute, payload, split_alternatives};

pub(crate) fn expand(input: &DeriveInput) -> syn::Result<TokenStream> {
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) =
        input.generics.split_for_impl();
    let codes = match (parse_status(&input.attrs)?, &input.data) {
        (_, Data::Union(_)) => {
            return Err(syn::Error::new_spanned(
                name,
                "Status cannot be derived for unions",
            ));
        },
        (Some(status), data) => {
            if let Data::Enum(data) = data {
                for variant in &data.variants {
                    if let Some(attr) = attribute(&variant.attrs, "status")? {
                        return Err(syn::Error::new_spanned(
                            attr,
                            "the enum already declares a common status",
                        ));
                    }
                }
            }
            Codes::single(&status)
        },
        (None, Data::Struct(_)) => {
            return Err(syn::Error::new_spanned(
                name,
                "specify the response status with #[status(...)]",
            ));
        },
        (None, Data::Enum(data)) => {
            let branches = data
                .variants
                .iter()
                .map(variant_status)
                .collect::<syn::Result<Vec<_>>>()?;
            if branches.is_empty() {
                return Err(syn::Error::new_spanned(
                    name,
                    "an empty enum has no statuses",
                ));
            }
            status_tree(&branches)
        },
    };
    let Codes { ty, expr } = codes;
    Ok(quote! {
        const _: () = {
            use ::sub60_endpoint as __endpoint;
            impl #impl_generics __endpoint::Status for #name #ty_generics #where_clause {
                type Codes = #ty;

                #[inline]
                fn statuses() -> Self::Codes { #expr }
            }
        };
    })
}

#[derive(Clone)]
struct Codes {
    ty: TokenStream,
    expr: TokenStream,
}

impl Codes {
    fn single(status: &Expr) -> Self {
        Self {
            ty: quote!(__endpoint::__private::StatusCode),
            expr: quote!(#status),
        }
    }
}

fn variant_status(variant: &syn::Variant) -> syn::Result<Codes> {
    if let Some(status) = parse_status(&variant.attrs)? {
        return Ok(Codes::single(&status));
    }
    if matches!(variant.fields, Fields::Unit) {
        return Err(syn::Error::new_spanned(
            &variant.ident,
            "missing #[status(...)] on this response variant",
        ));
    }
    let ty = payload(&variant.fields)?;
    let span = variant.ident.span();
    Ok(Codes {
        ty: quote_spanned!(span=> <#ty as __endpoint::Status>::Codes),
        expr: quote_spanned!(span=> <#ty as __endpoint::Status>::statuses()),
    })
}

fn parse_status(attrs: &[Attribute]) -> syn::Result<Option<Expr>> {
    attribute(attrs, "status")?.map(Attribute::parse_args).transpose()
}

fn status_tree(codes: &[Codes]) -> Codes {
    if let [code] = codes {
        return code.clone();
    }
    let (left, right) = split_alternatives(codes);
    let Codes { ty: l, expr: a } = status_tree(left);
    let Codes { ty: r, expr: b } = status_tree(right);
    Codes { ty: quote!((#l,#r)), expr: quote!((#a,#b)) }
}
