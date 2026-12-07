use proc_macro2::TokenStream;
use quote::quote;
use syn::ext::IdentExt;
use syn::spanned::Spanned;

struct CustomizationProtocolInput {
    /// `protocol` in `Some(protocol)`
    protocol: syn::Ident,
    /// `obj` in `obj.__ident__`
    bound_object: syn::Expr,
    /// `c"__ident__"` (derived from the field name)
    attribute_name: syn::LitCStr,
    /// Everything after the `let` joined with `&&`
    condition: TokenStream,
    then_block: syn::Block,
    else_expr: syn::Expr,
}

/// Flattens `a && b && c` into `[a, b, c]` (let-chains are left-associative).
fn flatten_and(expr: syn::Expr, out: &mut Vec<syn::Expr>) {
    match expr {
        syn::Expr::Binary(b) if matches!(b.op, syn::BinOp::And(_)) => {
            flatten_and(*b.left, out);
            flatten_and(*b.right, out);
        }
        other => out.push(other),
    }
}

fn parse_input(input: TokenStream) -> syn::Result<CustomizationProtocolInput> {
    const SHAPE: &str =
        "expected `if let Some(<ident>) = <expr>.<attribute> && <condition> { .. } else { .. }`";

    let expr_if: syn::ExprIf = syn::parse2(input)?;
    let cond_span = expr_if.cond.span();

    let mut parts = Vec::new();
    flatten_and(*expr_if.cond, &mut parts);
    let mut parts = parts.into_iter();

    // First element must be `let Some(protocol) = obj.__attr__`
    let Some(syn::Expr::Let(expr_let)) = parts.next() else {
        return Err(syn::Error::new(cond_span, SHAPE));
    };

    let protocol = match &*expr_let.pat {
        syn::Pat::TupleStruct(ts) if ts.path.is_ident("Some") && ts.elems.len() == 1 => match &ts
            .elems[0]
        {
            syn::Pat::Ident(pi) if pi.subpat.is_none() && pi.by_ref.is_none() => pi.ident.clone(),
            other => {
                return Err(syn::Error::new(
                    other.span(),
                    "expected a plain identifier inside `Some(..)`",
                ));
            }
        },
        other => {
            return Err(syn::Error::new(other.span(), "expected `Some(<ident>)` pattern"));
        }
    };

    let scrutinee_span = expr_let.expr.span();
    let syn::Expr::Field(field) = *expr_let.expr else {
        return Err(syn::Error::new(
            scrutinee_span,
            "expected `<object>.<attribute>` (e.g. `obj.__ident__`)",
        ));
    };
    let syn::Member::Named(member) = field.member else {
        return Err(syn::Error::new(
            scrutinee_span,
            "expected a named attribute, not a tuple index",
        ));
    };
    let bound_object = *field.base;

    let c_name =
        std::ffi::CString::new(member.unraw().to_string()).expect("identifiers never contain NUL");
    let attribute_name = syn::LitCStr::new(&c_name, member.span());

    // Remaining `&&` operands form the type-check condition
    let conds: Vec<syn::Expr> = parts.collect();
    let Some((first, rest)) = conds.split_first() else {
        return Err(syn::Error::new(
            cond_span,
            "expected a condition after the `let`, e.g. `&& PyObject_TypeCheck(..) == 1`",
        ));
    };
    let condition = quote! { #first #(&& #rest)* };

    let Some((_, else_expr)) = expr_if.else_branch else {
        return Err(syn::Error::new(
            expr_if.if_token.span(),
            "an `else` branch is required (it runs when the attribute exists but the condition fails)",
        ));
    };

    Ok(CustomizationProtocolInput {
        protocol,
        bound_object,
        attribute_name,
        condition,
        then_block: expr_if.then_branch,
        else_expr: *else_expr,
    })
}

pub fn expand(input: TokenStream) -> syn::Result<TokenStream> {
    let CustomizationProtocolInput {
        protocol,
        bound_object,
        attribute_name,
        condition,
        then_block,
        else_expr,
    } = parse_input(input)?;

    Ok(quote! {
        unsafe {
            const PROTOCOL: &'static std::ffi::CStr = #attribute_name;
            let __rq_bound = &#bound_object;

            #[cfg(Py_3_13)]
            let __rq_result = {
                let mut attribute: *mut pyo3::ffi::PyObject = std::ptr::null_mut();

                match pyo3::ffi::PyObject_GetOptionalAttrString(
                    __rq_bound.as_ptr(),
                    PROTOCOL.as_ptr(),
                    &mut attribute
                ) {
                    1 => Some(pyo3::Bound::from_owned_ptr(__rq_bound.py(), attribute)),
                    0 => None,
                    _ => {
                        return Err(pyo3::PyErr::fetch(__rq_bound.py()).into())
                    }
                }
            };

            #[cfg(not(Py_3_13))]
            let __rq_result = {
                let attribute: *mut pyo3::ffi::PyObject =
                    pyo3::ffi::PyObject_GetAttrString(__rq_bound.as_ptr(), PROTOCOL.as_ptr());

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

            if let Some(#protocol) = __rq_result {
                if #condition #then_block else #else_expr
            }
        }
    })
}
