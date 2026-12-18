use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::ParseStream;
use syn::{Attribute, Data, DeriveInput, Expr, Fields, Ident, LitStr, Token};

use crate::common::{attribute, payload, split_alternatives};

pub(crate) fn expand(input: &DeriveInput) -> syn::Result<TokenStream> {
    let default = parse_format(&input.attrs)?;
    let repr = match &input.data {
        Data::Struct(data) => {
            let repr = match (&data.fields, default) {
                (Fields::Named(_) | Fields::Unit, Some(format)) => {
                    format.repr(&input.ident, quote!(Self), false)
                },
                (Fields::Named(_), None) => {
                    return Err(syn::Error::new_spanned(
                        &input.ident,
                        "specify a format with #[body(...)]",
                    ));
                },
                (fields, default) => {
                    let ty = payload(fields)?;
                    let repr = match default {
                        Some(format) => format.repr(&input.ident, ty, false),
                        None => Repr::body(&ty),
                    };
                    case(fields, quote!(Self), repr).mapped()
                },
            };
            repr.described(&input.attrs)
        },
        Data::Enum(data) => {
            let cases = data
                .variants
                .iter()
                .map(|v| variant_body(v, default.as_ref()))
                .collect::<syn::Result<Vec<_>>>()?;
            if cases.is_empty() {
                return Err(syn::Error::new_spanned(
                    &input.ident,
                    "an empty enum has no body",
                ));
            }
            sum(&cases)
        },
        Data::Union(_) => {
            return Err(syn::Error::new_spanned(
                &input.ident,
                "Body cannot be derived for unions",
            ));
        },
    };
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) =
        input.generics.split_for_impl();
    let Repr { ty, expr } = repr;
    Ok(quote! {
        const _: () = {
            use ::sub60_endpoint as __endpoint;
            use __endpoint::Representation as _;
            impl #impl_generics __endpoint::Body for #name #ty_generics #where_clause {
                type Repr = #ty;

                #[inline]
                fn body_repr() -> Self::Repr { #expr }
            }
        };
    })
}

#[derive(Clone)]
struct Repr {
    ty: TokenStream,
    expr: TokenStream,
}

struct Case {
    repr: Repr,
    variant: TokenStream,
    payload: TokenStream,
}

struct Format {
    ty: syn::Type,
    expr: Expr,
    name: Option<LitStr>,
}

impl Case {
    fn mapped(self) -> Repr {
        let Self { repr: Repr { ty, expr }, variant, payload } = self;
        Repr {
            ty: quote!(__endpoint::Map<#ty, Self>),
            expr: quote!((#expr).imap(|#payload| #variant, |#variant| #payload)),
        }
    }
}

impl Format {
    fn repr(&self, name: &Ident, payload: TokenStream, unit: bool) -> Repr {
        let Self { ty, expr, name: override_name } = self;
        let variant = name;
        let name = override_name
            .clone()
            .unwrap_or_else(|| LitStr::new(&snake_case(name), name.span()));
        let (context_ty, context) = if unit {
            let unit = quote!(__endpoint::format::UnitVariant);
            (
                quote!(#unit<Self>),
                quote!(#unit { name: #name, construct: || Self::#variant }),
            )
        } else {
            (quote!(&'static str), quote!(#name))
        };
        let format = quote!(
            <#ty as __endpoint::format::Format<#payload, #context_ty>>
        );
        Repr {
            ty: quote!(#format::Repr),
            expr: quote!(#format::body(#expr, #context)),
        }
    }
}

impl Repr {
    fn body(ty: &TokenStream) -> Self {
        Self {
            ty: quote!(<#ty as __endpoint::Body>::Repr),
            expr: quote!(<#ty as __endpoint::Body>::body_repr()),
        }
    }

    fn described(self, attrs: &[Attribute]) -> Self {
        let Some(doc) = description(attrs) else { return self };
        let Self { ty, expr } = self;
        Self {
            ty: quote!(__endpoint::Described<#ty>),
            expr: quote!((#expr).described(#doc)),
        }
    }
}

fn variant_body(
    variant: &syn::Variant,
    default: Option<&Format>,
) -> syn::Result<Case> {
    let name = &variant.ident;
    let ty = payload(&variant.fields)?;
    let local = parse_format(&variant.attrs)?;
    let repr = match local.as_ref().or(default) {
        Some(format) => {
            format.repr(name, ty, matches!(variant.fields, Fields::Unit))
        },
        None => Repr::body(&ty),
    };
    Ok(case(
        &variant.fields,
        quote!(Self::#name),
        repr.described(&variant.attrs),
    ))
}

fn case(fields: &Fields, constructor: TokenStream, repr: Repr) -> Case {
    let (variant, payload) = if matches!(fields, Fields::Unit) {
        (constructor, quote!(()))
    } else {
        (quote!(#constructor(value)), quote!(value))
    };
    Case { repr, variant, payload }
}

fn sum(cases: &[Case]) -> Repr {
    fn tree(
        cases: &[Case],
        leaves: &mut Vec<TokenStream>,
        wrap: &dyn Fn(TokenStream) -> TokenStream,
    ) -> Repr {
        if let [case] = cases {
            leaves.push(wrap(case.payload.clone()));
            return case.repr.clone();
        }
        let (left, right) = split_alternatives(cases);
        let Repr { ty: l, expr: a } = tree(left, leaves, &|x| {
            wrap(quote!(::core::result::Result::Ok(#x)))
        });
        let Repr { ty: r, expr: b } = tree(right, leaves, &|x| {
            wrap(quote!(::core::result::Result::Err(#x)))
        });
        Repr {
            ty: quote!(__endpoint::Either<#l,#r>),
            expr: quote!((#a).or(#b)),
        }
    }
    let mut leaves = Vec::new();
    let Repr { ty, expr } = tree(cases, &mut leaves, &|x| x);
    let variants = cases.iter().map(|c| &c.variant).collect::<Vec<_>>();
    Repr {
        ty: quote!(__endpoint::Map<#ty, Self>),
        expr: quote!((#expr).imap(
            |value| match value { #(#leaves => #variants,)* },
            |value| match value { #(#variants => #leaves,)* },
        )),
    }
}

fn parse_format(attrs: &[Attribute]) -> syn::Result<Option<Format>> {
    let Some(attr) = attribute(attrs, "body")? else { return Ok(None) };
    attr.parse_args_with(|args: ParseStream<'_>| {
        let expr: Expr = args.parse()?;
        let ty = if args.peek(Token![=>]) {
            args.parse::<Token![=>]>()?;
            args.parse()?
        } else {
            let constructor = match &expr {
                Expr::Call(call) => &*call.func,
                other => other,
            };
            let Expr::Path(path) = constructor else {
                return Err(syn::Error::new_spanned(
                    &expr,
                    "supply the format type with #[body(expression => Type)]",
                ));
            };
            syn::parse_quote!(#path)
        };
        let name = if args.is_empty() {
            None
        } else {
            args.parse::<Token![,]>()?;
            let key = args.parse::<Ident>()?;
            if key != "name" {
                return Err(syn::Error::new(key.span(), "expected name"));
            }
            args.parse::<Token![=]>()?;
            Some(args.parse()?)
        };
        Ok(Format { ty, expr, name })
    })
    .map(Some)
}

fn description(attrs: &[Attribute]) -> Option<String> {
    let mut lines = Vec::new();

    for attr in attrs.iter().filter(|attr| attr.path().is_ident("doc")) {
        if let syn::Meta::NameValue(meta) = &attr.meta
            && let syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(line), ..
            }) = &meta.value
        {
            let line = line.value();
            lines.push(line.strip_prefix(' ').unwrap_or(&line).to_owned());
        }
    }

    let doc = lines.join("\n");

    match doc.trim() {
        "" => None,
        doc => Some(doc.to_owned()),
    }
}

fn snake_case(ident: &Ident) -> String {
    let mut snake_case = String::new();

    for (index, char) in ident.to_string().char_indices() {
        if index > 0 && char.is_uppercase() {
            snake_case.push('_');
        }
        snake_case.extend(char.to_lowercase());
    }

    snake_case
}
