use proc_macro2::Span;
use proc_macro2::TokenStream;
use quote::quote;
use syn::ext::IdentExt;
use syn::parse::Parse;
use syn::parse::ParseStream;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;

mod kw {
    syn::custom_keyword!(new);
    syn::custom_keyword!(deref);
}

struct ParsedAttrs {
    module: Option<syn::LitStr>,
    pyo3_args: Vec<syn::Meta>,
    derives: Vec<syn::Attribute>,
    other: Vec<syn::Attribute>,
}

struct ParentPyClass {
    vis: syn::Visibility,
    attrs: ParsedAttrs,
    extends: Option<syn::Path>,
    py_name: String,
    py_module: String,
    struct_name: syn::Ident,
    inner_type: syn::Path,
    deref_enum: Option<syn::Path>,
}

struct ChildPyClass {
    required_new: bool,
    attrs: ParsedAttrs,
    py_name: String,
    py_module: String,
    struct_name: syn::Ident,
    variant: syn::Path,
    variant_payload: Option<syn::Type>,
}

struct PyClassDispatchInput {
    parent: ParentPyClass,
    children: Vec<ChildPyClass>,
}

fn parse_attrs(attrs: Vec<syn::Attribute>) -> syn::Result<ParsedAttrs> {
    let mut module: Option<syn::LitStr> = None;
    let mut pyo3_args: Vec<syn::Meta> = Vec::new();
    let mut derives: Vec<syn::Attribute> = Vec::new();
    let mut other: Vec<syn::Attribute> = Vec::new();

    for attr in attrs {
        if attr.path().is_ident("module") {
            let nv = attr.meta.require_name_value()?;
            let syn::Expr::Lit(expr_lit) = &nv.value else {
                return Err(syn::Error::new(
                    nv.value.span(),
                    "expected string literal in `#[module = \"...\"]`",
                ));
            };
            let syn::Lit::Str(lit) = &expr_lit.lit else {
                return Err(syn::Error::new(
                    expr_lit.span(),
                    "expected string literal in `#[module = \"...\"]`",
                ));
            };
            if module.is_some() {
                return Err(syn::Error::new(attr.span(), "duplicate `#[module]` attribute"));
            }
            module = Some(lit.clone());
        } else if attr.path().is_ident("pyo3") {
            let list = attr.meta.require_list()?;
            let args: Punctuated<syn::Meta, syn::Token![,]> =
                list.parse_args_with(Punctuated::parse_terminated)?;
            pyo3_args.extend(args);
        } else if attr.path().is_ident("derive") {
            derives.push(attr);
        } else {
            other.push(attr);
        }
    }

    Ok(ParsedAttrs { module, pyo3_args, derives, other })
}

fn validate_module(module: &str, span: Span) -> syn::Result<()> {
    if module.is_empty() || module.split('.').any(|s| s.is_empty()) {
        return Err(syn::Error::new(
            span,
            "expected non-empty Python module path (e.g. `\"rapidquery.expr\"`)",
        ));
    }
    Ok(())
}

fn resolve_py_qualname(
    struct_name: &syn::Ident,
    explicit: Option<&syn::LitStr>,
    item_module: Option<&syn::LitStr>,
    inherited_module: Option<&str>,
) -> syn::Result<(String, String)> {
    if let Some(lit) = explicit {
        let value = lit.value();
        if let Some((module, name)) = value.rsplit_once('.') {
            if item_module.is_some() {
                return Err(syn::Error::new(
                    lit.span(),
                    "cannot combine `#[module = \"...\"]` with a qualified `\"module.Class\"` literal",
                ));
            }
            validate_module(module, lit.span())?;
            if name.is_empty() {
                return Err(syn::Error::new(lit.span(), "Python class name must not be empty"));
            }
            return Ok((module.to_owned(), name.to_owned()));
        }

        if value.is_empty() {
            return Err(syn::Error::new(lit.span(), "Python class name must not be empty"));
        }

        let module = match item_module {
            Some(m) => {
                let s = m.value();
                validate_module(&s, m.span())?;
                s
            }
            None => inherited_module
                .ok_or_else(|| {
                    syn::Error::new(
                        lit.span(),
                        "missing Python module; specify `#[module = \"...\"]` or `\"module.Class\"`",
                    )
                })?
                .to_owned(),
        };
        return Ok((module, value));
    }

    let module = match item_module {
        Some(m) => {
            let s = m.value();
            validate_module(&s, m.span())?;
            s
        }
        None => inherited_module
            .ok_or_else(|| {
                syn::Error::new(
                    struct_name.span(),
                    "missing Python module; specify `#[module = \"...\"]` or `\"module.Class\"`",
                )
            })?
            .to_owned(),
    };

    let raw_ident = struct_name.unraw().to_string();
    let Some(stripped) = raw_ident.strip_prefix("Py").filter(|n| !n.is_empty()) else {
        return Err(syn::Error::new(
            struct_name.span(),
            "struct name must start with `Py` (e.g. `PyFoo`) or provide an explicit Python name literal",
        ));
    };

    Ok((module, stripped.to_owned()))
}

fn extract_extends(pyo3_args: &[syn::Meta]) -> syn::Result<Option<syn::Path>> {
    let mut extends: Option<syn::Path> = None;
    for meta in pyo3_args {
        if meta.path().is_ident("extends") {
            let nv = meta.require_name_value()?;
            let syn::Expr::Path(expr_path) = &nv.value else {
                return Err(syn::Error::new(
                    nv.value.span(),
                    "expected type path in `#[pyo3(extends = ...)]`",
                ));
            };
            if extends.is_some() {
                return Err(syn::Error::new(meta.span(), "duplicate `extends` argument"));
            }
            extends = Some(expr_path.path.clone());
        }
    }
    Ok(extends)
}

impl Parse for PyClassDispatchInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let raw_attrs = input.call(syn::Attribute::parse_outer)?;
        let parent_attrs = parse_attrs(raw_attrs)?;
        let vis: syn::Visibility = input.parse()?;
        input.parse::<syn::Token![struct]>()?;
        let struct_name: syn::Ident = input.parse()?;

        let explicit_qualname: Option<syn::LitStr> =
            if input.peek(syn::LitStr) { Some(input.parse()?) } else { None };

        let paren_content;
        syn::parenthesized!(paren_content in input);
        let inner_type: syn::Path = paren_content.parse()?;
        let deref_enum = if paren_content.peek(syn::Token![as]) {
            paren_content.parse::<syn::Token![as]>()?;
            paren_content.parse::<kw::deref>()?;
            Some(paren_content.parse::<syn::Path>()?)
        } else {
            None
        };
        if !paren_content.is_empty() {
            return Err(paren_content.error("unexpected tokens inside parent type specification"));
        }

        let (py_module, py_name) = resolve_py_qualname(
            &struct_name,
            explicit_qualname.as_ref(),
            parent_attrs.module.as_ref(),
            None,
        )?;

        let extends = extract_extends(&parent_attrs.pyo3_args)?;
        let parent = ParentPyClass {
            vis,
            attrs: parent_attrs,
            extends,
            py_name,
            py_module: py_module.clone(),
            struct_name,
            inner_type,
            deref_enum,
        };

        let body;
        syn::braced!(body in input);

        let mut children = Vec::new();
        while !body.is_empty() {
            let child_raw_attrs = body.call(syn::Attribute::parse_outer)?;
            let child_attrs = parse_attrs(child_raw_attrs)?;
            let required_new = body.parse::<kw::new>().is_ok();
            let child_struct_name: syn::Ident = body.parse()?;
            let child_explicit: Option<syn::LitStr> =
                if body.peek(syn::LitStr) { Some(body.parse()?) } else { None };

            body.parse::<syn::Token![=>]>()?;
            let variant: syn::Path = body.parse()?;

            let variant_payload = if body.peek(syn::token::Paren) {
                let payload_buf;
                syn::parenthesized!(payload_buf in body);
                let ty: syn::Type = payload_buf.parse()?;
                if !payload_buf.is_empty() {
                    return Err(payload_buf.error("unexpected tokens after payload type"));
                }
                Some(ty)
            } else {
                None
            };

            let (child_module, child_py_name) = resolve_py_qualname(
                &child_struct_name,
                child_explicit.as_ref(),
                child_attrs.module.as_ref(),
                Some(&py_module),
            )?;

            children.push(ChildPyClass {
                required_new,
                attrs: child_attrs,
                py_name: child_py_name,
                py_module: child_module,
                struct_name: child_struct_name,
                variant,
                variant_payload,
            });

            if !body.is_empty() {
                body.parse::<syn::Token![,]>()?;
            }
        }

        Ok(Self { parent, children })
    }
}

fn qualify_variant(variant: &syn::Path, enum_path: &syn::Path) -> syn::Path {
    if variant.segments.len() == 1 && variant.leading_colon.is_none() {
        let mut full = enum_path.clone();
        full.segments.push(variant.segments[0].clone());
        full
    } else {
        variant.clone()
    }
}

fn parent_initializer(parent: &ParentPyClass, parent_expr: TokenStream) -> TokenStream {
    let parent_name = &parent.struct_name;
    if let Some(base) = &parent.extends {
        quote! {
            pyo3::PyClassInitializer::from(<#base as Default>::default())
                .add_subclass(#parent_name(#parent_expr))
        }
    } else {
        quote! {
            pyo3::PyClassInitializer::from(#parent_name(#parent_expr))
        }
    }
}

impl ParentPyClass {
    fn generate(&self, children: &[ChildPyClass]) -> TokenStream {
        let module_lit = syn::LitStr::new(&self.py_module, Span::call_site());
        let name_lit = syn::LitStr::new(&self.py_name, Span::call_site());

        let vis = &self.vis;
        let derives = &self.attrs.derives;
        let other_attrs = &self.attrs.other;
        let extra_pyo3 = &self.attrs.pyo3_args;
        let struct_name = &self.struct_name;
        let inner_type = &self.inner_type;
        let enum_path = self.deref_enum.as_ref().unwrap_or(inner_type);

        let scrutinee = if self.deref_enum.is_some() {
            quote! { self.as_ref() }
        } else {
            quote! { &self }
        };

        let init_parent = parent_initializer(self, quote! { self });
        let into_py_arms = children.iter().map(|child| {
            let child_name = &child.struct_name;
            let full_variant = qualify_variant(&child.variant, enum_path);
            let pat = if child.variant_payload.is_some() {
                quote! { #full_variant(..) }
            } else {
                quote! { #full_variant }
            };
            quote! {
                #pat => pyo3::Bound::new(
                    py,
                    #init_parent.add_subclass(#child_name),
                ).map(pyo3::Bound::into_any),
            }
        });

        quote! {
            #(#other_attrs)*
            #(#derives)*
            #[pyo3::pyclass(
                module = #module_lit,
                name = #name_lit,
                immutable_type,
                frozen,
                subclass
                #(, #extra_pyo3)*
            )]
            #vis struct #struct_name(#inner_type);

            impl AsRef<#inner_type> for #struct_name {
                fn as_ref(&self) -> &#inner_type {
                    &self.0
                }
            }

            impl From<#inner_type> for #struct_name {
                fn from(value: #inner_type) -> Self {
                    Self(value)
                }
            }

            impl From<#struct_name> for #inner_type {
                fn from(value: #struct_name) -> Self {
                    value.0
                }
            }

            impl<'py> pyo3::IntoPyObject<'py> for #inner_type {
                type Target = pyo3::PyAny;
                type Output = pyo3::Bound<'py, Self::Target>;
                type Error = pyo3::PyErr;

                fn into_pyobject(
                    self,
                    py: pyo3::Python<'py>,
                ) -> Result<Self::Output, Self::Error> {
                    match #scrutinee {
                        #(#into_py_arms)*
                    }
                }
            }
        }
    }
}

impl ChildPyClass {
    fn generate(&self, parent: &ParentPyClass) -> TokenStream {
        let module_lit = syn::LitStr::new(&self.py_module, Span::call_site());
        let name_lit = syn::LitStr::new(&self.py_name, Span::call_site());

        let vis = &parent.vis;
        let parent_derives = &parent.attrs.derives;
        let child_derives = &self.attrs.derives;
        let other_attrs = &self.attrs.other;
        let extra_pyo3 = &self.attrs.pyo3_args;

        let parent_name = &parent.struct_name;
        let inner_type = &parent.inner_type;
        let enum_path = parent.deref_enum.as_ref().unwrap_or(inner_type);
        let full_variant = qualify_variant(&self.variant, enum_path);
        let struct_name = &self.struct_name;

        let structure = quote! {
            #(#other_attrs)*
            #(#parent_derives)*
            #(#child_derives)*
            #[pyo3::pyclass(
                module = #module_lit,
                name = #name_lit,
                immutable_type,
                frozen
                #(, #extra_pyo3)*
                , extends = #parent_name
            )]
            #vis struct #struct_name;
        };

        let init_parent = parent_initializer(parent, quote! { parent });
        let helpers = if let Some(payload_ty) = &self.variant_payload {
            let as_super = if parent.deref_enum.is_some() {
                quote! { &*slf.as_super().0 }
            } else {
                quote! { &slf.as_super().0 }
            };

            quote! {
                impl #struct_name {
                    #[allow(dead_code)]
                    #[inline]
                    fn to_inner<'a>(slf: &'a pyo3::PyRef<'a, Self>) -> &'a #payload_ty {
                        match #as_super {
                            #full_variant(v) => v,
                            _ => unsafe { std::hint::unreachable_unchecked() },
                        }
                    }

                    #[allow(dead_code)]
                    #[inline]
                    fn init(inner: #payload_ty) -> pyo3::PyClassInitializer<Self> {
                        let parent: #inner_type = #full_variant(inner).into();
                        #init_parent.add_subclass(Self)
                    }
                }
            }
        } else {
            quote! {
                impl #struct_name {
                    #[allow(dead_code)]
                    #[inline]
                    fn init() -> pyo3::PyClassInitializer<Self> {
                        let parent: #inner_type = #full_variant.into();
                        #init_parent.add_subclass(Self)
                    }
                }
            }
        };

        let pymethods = if self.required_new {
            let body = if let Some(payload_ty) = &self.variant_payload {
                quote! { Self::init(<#payload_ty as Default>::default()) }
            } else {
                quote! { Self::init() }
            };

            quote! {
                #[pyo3::pymethods]
                impl #struct_name {
                    #[new]
                    fn __new__() -> pyo3::PyClassInitializer<Self> {
                        #body
                    }
                }
            }
        } else {
            quote! {}
        };

        quote! {
            #structure
            #helpers
            #pymethods
        }
    }
}

pub fn expand(input: TokenStream) -> syn::Result<TokenStream> {
    let PyClassDispatchInput { parent, children } = syn::parse2(input)?;

    let parent_tokens = parent.generate(&children);
    let children_tokens: Vec<TokenStream> = children.iter().map(|c| c.generate(&parent)).collect();

    Ok(quote! {
        #parent_tokens
        #(#children_tokens)*
    })
}
