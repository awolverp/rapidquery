//! Procedural macros used across `rapidquery`.
//!
//! - [`pyclass`]: Attribute macro wrapping `#[pyo3::pyclass]` with a required `"module.Class"`
//!   path (and `gil_used = false` support).
//!
//! - [`pyclass_dispatch!`]: Generates a parent `#[pyclass]` enum wrapper, concrete Python
//!   subclasses for each variant, `init`/`to_inner` helpers, and `pyo3::IntoPyObject`.
//!
//! - [`py_protocol!`]: Fast CPython attribute-protocol lookup with `match`-style dispatch.
//!
//! - [`define_options`]: Attribute macro generating fieldless `enum` and `bitflags` helper types inline.

use proc_macro::TokenStream;

mod define_options;
mod py_protocol;
mod pyclass;
mod pyclass_dispatch;

/// Defines a pyo3 class with a required module path.
///
/// ```ignore
/// #[pyclass("foo.Bar")]
/// struct Bar;
/// ```
///
/// ```ignore
/// #[pyclass("foo" + "Bar", subclass)]
/// struct Bar;
/// ```
#[proc_macro_attribute]
pub fn pyclass(attr: TokenStream, item: TokenStream) -> TokenStream {
    match pyclass::expand(attr.into(), item.into()) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

/// Generates a parent `#[pyclass]` enum wrapper, concrete Python subclasses for each
/// variant, `init`/`to_inner` helpers, and `pyo3::IntoPyObject` for the wrapped type.
///
/// ```ignore
/// pyclass_dispatch! {
///     #[module = "foo"]
///     #[derive(Debug, Clone)]
///     #[pyo3(generic)]
///     pub struct PyEnum(Enum) {
///         new PyInteger => Integer,
///         PyFloat => Float(f64),
///     }
/// }
/// ```
///
/// ```ignore
/// pyclass_dispatch! {
///     #[module = "foo"]
///     #[derive(Debug)]
///     pub struct PyWrapper(ArcWrapper as deref Enum) {
///         new PyInteger => Integer(IntegerType),
///     }
/// }
/// ```
#[proc_macro]
pub fn pyclass_dispatch(input: TokenStream) -> TokenStream {
    match pyclass_dispatch::expand(input.into()) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

/// Performs a fast CPython attribute-protocol check using `match`-style syntax.
///
/// The `Some(p) if cond` arm runs when the attribute exists and `cond` holds,
/// `Some(p)` runs when the attribute exists and `cond` fails, and an optional
/// `None` arm runs when the attribute is absent (defaulting to a no-op).
/// Non-`AttributeError` exceptions propagate immediately via `return Err(...)`.
///
/// ```ignore
/// rapidquery_macros::py_protocol! {
///     match obj.__serializer__ {
///         Some(protocol) if /* condition */ => {
///             /* OK */
///         }
///         Some(protocol) => {
///             /* type mismatch */
///         }
///     }
/// }
/// ```
#[proc_macro]
pub fn py_protocol(input: TokenStream) -> TokenStream {
    match py_protocol::expand(input.into()) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

/// generates the `enum` / `bitflags` types that the
/// fields of a config struct refer to.
///
/// Each field declares its type's body with a `#[define(..)]` attribute. The
/// type name is taken from the field's type (`Option<..>` is looked through),
/// and the field's doc comments become the type's docs.
///
/// ```ignore
/// #[define_options]
/// pub struct LikeConfig {
///     /// Where an inlined `ESCAPE` clause is legal.
///     #[define(bits { SCALAR, ANY })]
///     pub escape: LikeEscape,
///
///     /// How `LIKE ANY` is rendered.
///     #[define(enum { OrExpansion, ArrayConstructor, PatternList })]
///     pub any: LikeAny,
/// }
/// ```
///
/// This mirrors `pyo3_constructor!`, where the same fields are written as
/// `bits LikeEscape { SCALAR, ANY }` / `enum LikeAny { .. }`.
///
/// * `enum { A, B }` — a fieldless enum
/// * `bits { A, B }` — a `u16` bitflags type. Flags get bit `1 << index`
///   automatically; write `A = <expr>` to override the value.
#[proc_macro_attribute]
pub fn define_options(attr: TokenStream, item: TokenStream) -> TokenStream {
    match define_options::expand(attr.into(), item.into()) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}
