use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::Parse;
use syn::parse::ParseStream;

mod kw {
    syn::custom_keyword!(new);
    syn::custom_keyword!(generic);
}

struct ParentPyClass {
    required_generic: bool,
    attrs: Vec<syn::Attribute>,
    py_name: String,
    py_module: String,
    struct_name: syn::Ident,
    inner_enum: syn::Path,
}

struct ChildPyClass {
    required_new: bool,
    attrs: Vec<syn::Attribute>,
    py_name: String,
    py_module: String,
    struct_name: syn::Ident,
    variant: syn::Ident,
    variant_inner: Option<syn::Path>,
}

struct PyClassDispatchInput {
    parent: ParentPyClass,
    children: Vec<ChildPyClass>,
}

fn parse_qualname(input: ParseStream) -> syn::Result<(String, String)> {
    let first: syn::LitStr = input.parse()?;
    if input.peek(syn::Token![+]) {
        // Concat syntax
        //
        // "module" + "name"
        input.parse::<syn::Token![+]>()?;
        let class_name: syn::LitStr = input.parse()?;
        let module = first.value();
        let module = module.strip_suffix('.').unwrap_or(&module);
        if module.is_empty() || class_name.value().is_empty() {
            return Err(syn::Error::new(
                class_name.span(),
                "expected \"module\" + \"Class\" with non-empty module and class name",
            ));
        }
        Ok((module.to_owned(), class_name.value()))
    } else {
        // Literal string syntax
        //
        // "module.name"
        let value = first.value();
        let Some((module, name)) = value.rsplit_once('.') else {
            return Err(syn::Error::new(
                first.span(),
                "expected \"module.Class\" or \"module\" + \"Class\"; module is required",
            ));
        };
        if module.is_empty() || name.is_empty() || module.split('.').any(|s| s.is_empty()) {
            return Err(syn::Error::new(
                first.span(),
                "expected \"module.Class\" with non-empty module and class name",
            ));
        }
        Ok((module.to_owned(), name.to_owned()))
    }
}

impl Parse for ParentPyClass {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let attrs = input.call(syn::Attribute::parse_outer)?;
        let required_generic = input.parse::<kw::generic>().is_ok();

        let (module, name) = parse_qualname(input)?;
        let struct_name: syn::Ident = input.parse()?;

        let paren_content;
        syn::parenthesized!(paren_content in input);

        let inner_enum: syn::Path = paren_content.parse()?;

        Ok(Self {
            required_generic,
            attrs,
            py_name: name,
            py_module: module,
            struct_name,
            inner_enum,
        })
    }
}

impl Parse for ChildPyClass {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let attrs = input.call(syn::Attribute::parse_outer)?;
        let required_new = input.parse::<kw::new>().is_ok();

        let (module, name) = parse_qualname(input)?;
        let struct_name: syn::Ident = input.parse()?;

        input.parse::<syn::Token![=>]>()?;

        let variant: syn::Ident = input.parse()?;

        let mut variant_inner: Option<syn::Path> = None;
        if input.peek(syn::token::Paren) {
            let paren_content;
            syn::parenthesized!(paren_content in input);

            variant_inner = Some(paren_content.parse()?);
        }

        Ok(Self {
            required_new,
            attrs,
            py_name: name,
            py_module: module,
            struct_name,
            variant,
            variant_inner,
        })
    }
}

impl Parse for PyClassDispatchInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let parent: ParentPyClass = input.parse()?;

        let mut children: Vec<ChildPyClass> = Vec::new();
        while input.peek(syn::token::Comma) {
            input.parse::<syn::token::Comma>()?;
            if input.is_empty() {
                break;
            }
            children.push(input.parse()?);
        }

        Ok(Self { parent, children })
    }
}

impl ParentPyClass {
    fn generate(self) -> TokenStream {
        let module = self.py_module;
        let name = self.py_name;

        let args: TokenStream = {
            if self.required_generic {
                format!("module = \"{module}\", name = \"{name}\", immutable_type, frozen, subclass, generic")
                    .parse()
                    .expect("pyclass args")
            } else {
                format!(
                    "module = \"{module}\", name = \"{name}\", immutable_type, frozen, subclass"
                )
                .parse()
                .expect("pyclass args")
            }
        };

        let attrs = self.attrs;
        let struct_name = self.struct_name;
        let inner_enum = self.inner_enum;

        quote! {
            #(#attrs)*
            #[pyo3::pyclass(#args)]
            pub struct #struct_name(#inner_enum);

            impl AsRef<#inner_enum> for #struct_name {
                fn as_ref(&self) -> &#inner_enum {
                    &self.0
                }
            }

            impl From<#inner_enum> for #struct_name {
                fn from(value: #inner_enum) -> Self {
                    Self(value)
                }
            }

            impl From<#struct_name> for #inner_enum {
                fn from(value: #struct_name) -> Self {
                    value.0
                }
            }
        }
    }
}

impl ChildPyClass {
    fn generate(self, parent_name: &syn::Ident, inner_enum: &syn::Path) -> TokenStream {
        let module = self.py_module;
        let name = self.py_name;

        let args: TokenStream =
            format!("module = \"{module}\", name = \"{name}\", immutable_type, frozen")
                .parse()
                .expect("pyclass args");

        let attrs = self.attrs;
        let struct_name = self.struct_name;
        let variant = self.variant;

        let structure = quote! {
            #(#attrs)*
            #[pyo3::pyclass(#args, extends=#parent_name)]
            pub struct #struct_name;
        };

        let to_inner_method = {
            if let Some(variant_inner) = &self.variant_inner {
                quote! {
                    impl #struct_name {
                        #[inline]
                        fn to_inner<'a>(slf: &'a pyo3::PyRef<'a, Self>) -> &'a #variant_inner {
                            match &slf.as_super().0 {
                                #inner_enum::#variant(v) => v,
                                _ => unsafe { std::hint::unreachable_unchecked() },
                            }
                        }
                    }
                }
            } else {
                quote! {}
            }
        };

        let pymethods = {
            if self.required_new {
                if let Some(variant_inner) = &self.variant_inner {
                    quote! {
                        #[pyo3::pymethods]
                        impl #struct_name {
                            #[new]
                            fn __new__() -> pyo3::PyClassInitializer<Self> {
                                pyo3::PyClassInitializer::from(#parent_name(#inner_enum::#variant(#variant_inner::default()))).add_subclass(Self)
                            }
                        }
                    }
                } else {
                    quote! {
                        #[pyo3::pymethods]
                        impl #struct_name {
                            #[new]
                            fn __new__() -> pyo3::PyClassInitializer<Self> {
                                pyo3::PyClassInitializer::from(#parent_name(#inner_enum::#variant)).add_subclass(Self)
                            }
                        }
                    }
                }
            } else {
                quote! {}
            }
        };

        quote! {
            #structure
            #to_inner_method
            #pymethods
        }
    }
}

pub fn expand(input: TokenStream) -> syn::Result<TokenStream> {
    let PyClassDispatchInput { parent, children } = syn::parse2(input)?;

    let inner_enum = parent.inner_enum.clone();
    let parent_name = parent.struct_name.clone();

    let parent = parent.generate();
    let children: Vec<TokenStream> =
        children.into_iter().map(|x| x.generate(&parent_name, &inner_enum)).collect();

    Ok(quote! {
        #parent
        #(#children)*
    })
}
