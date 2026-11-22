//! Proc-macro implementation for `#[define_options]`.
//!
//! Assisted-by: Claude

use proc_macro2::Literal;
use proc_macro2::TokenStream;
use quote::quote;
use syn::Attribute;
use syn::Data;
use syn::DeriveInput;
use syn::Expr;
use syn::Field;
use syn::Fields;
use syn::GenericArgument;
use syn::Ident;
use syn::PathArguments;
use syn::Token;
use syn::Type;
use syn::Variant;
use syn::Visibility;
use syn::ext::IdentExt;
use syn::parse::Parse;
use syn::parse::ParseStream;
use syn::punctuated::Punctuated;

/// Name of the helper attribute placed on struct fields.
const HELPER_ATTR: &str = "define";

/// Maximum number of flags that fit in a `u16` bitflags type.
const MAX_FLAGS: usize = u16::BITS as usize;

/// A single flag entry inside `#[define(bits { .. })]`.
struct Flag {
    attrs: Vec<Attribute>,
    ident: Ident,
    /// Explicit bit value; `None` defaults to `1 << index`.
    value: Option<Expr>,
}

/// The parsed body of a `#[define(..)]` attribute.
enum Body {
    Enum(Vec<Variant>),
    Bits(Vec<Flag>),
}

/// A generated enum or bitflags type emitted alongside the annotated struct.
struct GeneratedType {
    name: Ident,
    vis: Visibility,
    docs: Vec<Attribute>,
    body: Body,
}

impl Parse for Flag {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let attrs = input.call(Attribute::parse_outer)?;
        let ident: Ident = input.parse()?;
        let value = if input.peek(Token![=]) {
            input.parse::<Token![=]>()?;
            Some(input.parse()?)
        } else {
            None
        };
        Ok(Self { attrs, ident, value })
    }
}

impl Parse for Body {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        if input.peek(Token![enum]) {
            input.parse::<Token![enum]>()?;
            return Ok(Self::Enum(parse_braced(input, "variant")?));
        }

        let word = Ident::parse_any(input)?;
        if word != "bits" {
            return Err(syn::Error::new_spanned(word, "expected `enum { .. }` or `bits { .. }`"));
        }

        let flags: Vec<Flag> = parse_braced(input, "flag")?;
        if flags.len() > MAX_FLAGS {
            return Err(syn::Error::new_spanned(
                &flags[MAX_FLAGS].ident,
                format!("a `u16` bitflags type holds at most {MAX_FLAGS} flags"),
            ));
        }
        Ok(Self::Bits(flags))
    }
}

impl GeneratedType {
    fn into_tokens(self) -> TokenStream {
        let Self { name, vis, docs, body } = self;

        match body {
            Body::Enum(variants) => {
                quote! {
                    #(#docs)*
                    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
                    #vis enum #name {
                        #(#variants),*
                    }
                }
            }
            Body::Bits(flags) => {
                let flag_defs = flags.into_iter().enumerate().map(|(index, flag)| {
                    let Flag { attrs, ident, value } = flag;
                    let value = match value {
                        Some(expr) => quote!(#expr),
                        None => {
                            let bit = Literal::usize_unsuffixed(index);
                            quote!(1 << #bit)
                        }
                    };
                    quote!(#(#attrs)* const #ident = #value;)
                });
                quote! {
                    ::bitflags::bitflags! {
                        #(#docs)*
                        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
                        #vis struct #name: u16 {
                            #(#flag_defs)*
                        }
                    }
                }
            }
        }
    }
}

/// Parses `{ item, item, .. }`, requiring at least one item.
fn parse_braced<T: Parse>(input: ParseStream<'_>, what: &str) -> syn::Result<Vec<T>> {
    let content;
    let brace = syn::braced!(content in input);
    let items: Vec<T> =
        Punctuated::<T, Token![,]>::parse_terminated(&content)?.into_iter().collect();

    if items.is_empty() {
        return Err(syn::Error::new(brace.span.join(), format!("expected at least one {what}")));
    }
    Ok(items)
}

/// Returns `T` if `ty` is `Option<T>`, otherwise returns `ty` unchanged.
fn unwrap_option(ty: &Type) -> &Type {
    if let Type::Path(path) = ty
        && let Some(segment) = path.path.segments.last()
        && segment.ident == "Option"
        && let PathArguments::AngleBracketed(args) = &segment.arguments
        && args.args.len() == 1
        && let GenericArgument::Type(inner) = &args.args[0]
    {
        return inner;
    }
    ty
}

/// Extracts and removes the `#[define(..)]` attribute from `field`, if present.
///
/// The helper attribute is always stripped so the compiler does not see it.
fn take_generated_type(field: &mut Field) -> syn::Result<Option<GeneratedType>> {
    let mut parsed_body = None;
    for attr in &field.attrs {
        if !attr.path().is_ident(HELPER_ATTR) {
            continue;
        }
        if parsed_body.is_some() {
            return Err(syn::Error::new_spanned(
                attr,
                format!("a field can have at most one `#[{HELPER_ATTR}(..)]`"),
            ));
        }
        parsed_body = Some(attr.parse_args::<Body>()?);
    }
    field.attrs.retain(|attr| !attr.path().is_ident(HELPER_ATTR));

    let Some(body) = parsed_body else {
        return Ok(None);
    };

    let name = match unwrap_option(&field.ty) {
        Type::Path(path) => path.path.get_ident().cloned(),
        _ => None,
    }
    .ok_or_else(|| {
        syn::Error::new_spanned(
            &field.ty,
            format!("`#[{HELPER_ATTR}(..)]` needs a plain type name (or `Option<Name>`)"),
        )
    })?;

    let docs = field.attrs.iter().filter(|attr| attr.path().is_ident("doc")).cloned().collect();

    Ok(Some(GeneratedType { name, vis: field.vis.clone(), docs, body }))
}

/// Expands the `#[define_options]` attribute macro on a struct with named fields.
///
/// Emits each inline `#[define(..)]` enum or bitflags definition alongside the
/// original struct with the helper attributes stripped.
///
/// # Errors
///
/// Returns an error if `item` is not a struct with named fields, or if any
/// `#[define(..)]` attribute is malformed or duplicated on a single field.
pub fn expand(_attr: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let mut input: DeriveInput = syn::parse2(item)?;
    let mut generated = Vec::new();

    let Data::Struct(data) = &mut input.data else {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "`#[define_options]` can only be used on structs",
        ));
    };
    let Fields::Named(fields) = &mut data.fields else {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "`#[define_options]` requires a struct with named fields",
        ));
    };

    for field in &mut fields.named {
        if let Some(ty) = take_generated_type(field)? {
            generated.push(ty.into_tokens());
        }
    }

    Ok(quote! {
        #(#generated)*
        #input
    })
}
