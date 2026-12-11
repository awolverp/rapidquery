use proc_macro2::TokenStream;
use quote::quote;
use syn::ext::IdentExt;
use syn::spanned::Spanned;

struct PyProtocolInput {
    bound_object: syn::Expr,
    attribute_name: syn::LitCStr,
    ok_ident: syn::Ident,
    ok_guard: syn::Expr,
    ok_body: syn::Expr,
    mismatch_pat: syn::Pat,
    mismatch_body: syn::Expr,
    none_body: Option<syn::Expr>,
}

fn parse_some_pat(pat: &syn::Pat, allow_wild: bool) -> syn::Result<syn::Pat> {
    let syn::Pat::TupleStruct(ts) = pat else {
        return Err(syn::Error::new(pat.span(), "expected `Some(<ident>)` arm pattern"));
    };
    if !ts.path.is_ident("Some") || ts.elems.len() != 1 {
        return Err(syn::Error::new(pat.span(), "expected `Some(<ident>)` arm pattern"));
    }
    match &ts.elems[0] {
        syn::Pat::Ident(pi) if pi.subpat.is_none() && pi.by_ref.is_none() => {
            Ok(ts.elems[0].clone())
        }
        syn::Pat::Wild(_) if allow_wild => Ok(ts.elems[0].clone()),
        other => Err(syn::Error::new(
            other.span(),
            if allow_wild {
                "expected an identifier or `_` inside `Some(..)`"
            } else {
                "expected a plain identifier inside `Some(..)`"
            },
        )),
    }
}

fn is_none_pat(pat: &syn::Pat) -> bool {
    match pat {
        syn::Pat::Ident(pi) => pi.ident == "None" && pi.subpat.is_none() && pi.by_ref.is_none(),
        syn::Pat::Path(pp) => pp.qself.is_none() && pp.path.is_ident("None"),
        _ => false,
    }
}

fn parse_input(input: TokenStream) -> syn::Result<PyProtocolInput> {
    let expr_match: syn::ExprMatch = syn::parse2(input)?;

    let scrutinee_span = expr_match.expr.span();
    let syn::Expr::Field(field) = *expr_match.expr else {
        return Err(syn::Error::new(
            scrutinee_span,
            "expected `match <object>.<attribute> { ... }` (e.g. `match obj.__expr__ { ... }`)",
        ));
    };
    let syn::Member::Named(member) = field.member else {
        return Err(syn::Error::new(
            scrutinee_span,
            "expected a named Python attribute, not a tuple index",
        ));
    };
    let bound_object = *field.base;

    let c_name =
        std::ffi::CString::new(member.unraw().to_string()).expect("identifiers never contain NUL");
    let attribute_name = syn::LitCStr::new(&c_name, member.span());

    let mut ok_arm: Option<(syn::Ident, syn::Expr, syn::Expr)> = None;
    let mut mismatch_arm: Option<(syn::Pat, syn::Expr)> = None;
    let mut none_body: Option<syn::Expr> = None;

    for arm in expr_match.arms {
        match arm.pat {
            syn::Pat::Guard(pg) => {
                if is_none_pat(&pg.pat) {
                    return Err(syn::Error::new(
                        pg.guard.span(),
                        "`None` arm cannot have an `if` guard",
                    ));
                }
                if ok_arm.is_some() {
                    return Err(syn::Error::new(
                        pg.pat.span(),
                        "duplicate guarded `Some(<ident>) if ...` arm",
                    ));
                }
                let syn::Pat::Ident(pi) = parse_some_pat(&pg.pat, false)? else {
                    unreachable!("parse_some_pat(_, false) only returns Pat::Ident");
                };
                ok_arm = Some((pi.ident, *pg.guard, *arm.body));
            }
            pat if is_none_pat(&pat) => {
                if none_body.is_some() {
                    return Err(syn::Error::new(pat.span(), "duplicate `None` arm"));
                }
                none_body = Some(*arm.body);
            }
            pat => {
                if mismatch_arm.is_some() {
                    return Err(syn::Error::new(
                        pat.span(),
                        "duplicate unguarded `Some(<ident>)` mismatch arm",
                    ));
                }
                let parsed_pat = parse_some_pat(&pat, true)?;
                mismatch_arm = Some((parsed_pat, *arm.body));
            }
        }
    }

    let Some((ok_ident, ok_guard, ok_body)) = ok_arm else {
        return Err(syn::Error::new(
            expr_match.match_token.span(),
            "missing `Some(<ident>) if <condition> => { ... }` arm",
        ));
    };
    let Some((mismatch_pat, mismatch_body)) = mismatch_arm else {
        return Err(syn::Error::new(
            expr_match.match_token.span(),
            "missing `Some(<ident>) => { ... }` mismatch arm",
        ));
    };

    Ok(PyProtocolInput {
        bound_object,
        attribute_name,
        ok_ident,
        ok_guard,
        ok_body,
        mismatch_pat,
        mismatch_body,
        none_body,
    })
}

pub fn expand(input: TokenStream) -> syn::Result<TokenStream> {
    let PyProtocolInput {
        bound_object,
        attribute_name,
        ok_ident,
        ok_guard,
        ok_body,
        mismatch_pat,
        mismatch_body,
        none_body,
    } = parse_input(input)?;

    let none_arm = none_body.map_or_else(|| quote! { {} }, |expr| quote! { #expr });

    Ok(quote! {
        unsafe {
            const __RQ_PROTOCOL_ATTR: &'static std::ffi::CStr = #attribute_name;
            let __rq_bound = &#bound_object;

            #[cfg(Py_3_13)]
            let __rq_result = {
                let mut attribute: *mut pyo3::ffi::PyObject = std::ptr::null_mut();

                match pyo3::ffi::PyObject_GetOptionalAttrString(
                    __rq_bound.as_ptr(),
                    __RQ_PROTOCOL_ATTR.as_ptr(),
                    &mut attribute,
                ) {
                    1 => Some(pyo3::Bound::from_owned_ptr(__rq_bound.py(), attribute)),
                    0 => None,
                    _ => return Err(pyo3::PyErr::fetch(__rq_bound.py()).into()),
                }
            };

            #[cfg(not(Py_3_13))]
            let __rq_result = {
                let attribute: *mut pyo3::ffi::PyObject = pyo3::ffi::PyObject_GetAttrString(
                    __rq_bound.as_ptr(),
                    __RQ_PROTOCOL_ATTR.as_ptr(),
                );

                if attribute.is_null() {
                    if pyo3::ffi::PyErr_ExceptionMatches(pyo3::ffi::PyExc_AttributeError) != 1 {
                        return Err(pyo3::PyErr::fetch(__rq_bound.py()).into());
                    } else {
                        pyo3::ffi::PyErr_Clear();
                        None
                    }
                } else {
                    Some(pyo3::Bound::from_owned_ptr(__rq_bound.py(), attribute))
                }
            };

            match __rq_result {
                Some(#ok_ident) if #ok_guard => #ok_body,
                Some(#mismatch_pat) => #mismatch_body,
                None => #none_arm,
            }
        }
    })
}
