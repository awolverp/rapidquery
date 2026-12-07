//! Procedural macros used across `rapidquery`.
//!
//! - [`pyclass`]: Attribute macro wrapping `#[pyo3::pyclass]` with a required `"module.Class"`
//!   path (and `gil_used = false` support).
//!
//! - [`pyclass_dispatch!`]: Generates a parent `#[pyclass]` enum wrapper plus concrete Python subclasses
//!   for each enum variant.
//!
//! - [`cust_protocol!`]: Fast CPython attribute-protocol check.
//!
//! - [`define_options`]: Attribute macro generating fieldless `enum` and `bitflags` helper types inline.

use proc_macro::TokenStream;

mod cust_protocol;
mod define_options;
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

/// Defines a pyo3 class with `subclass`, and generates its children as empty structs. Also each struct
/// will have `inner(slf: pyo3::PyRef<'_, Self>) -> variant` method.
///
/// ```ignore
/// pyclass_dispatch! {
///     // `generic` means mark class as generic
///     generic "foo.Enum" PyEnum(Enum),
///
///     // `new` means implement a simple __new__ method.
///     new "foo.Integer" PyInteger => Integer,
///     "foo.Float" PyFloat => Float,
/// }
/// ```
///
/// ```ignore
/// pyclass_dispatch! {
///     // `generic` means mark class as generic
///     generic "foo.Enum" PyEnum(Arc<Enum>),
///
///     // `new` means implement a simple __new__ method.
///     // Note that `IntegerType` must have implemented `Default` to generate `new` method.
///     // `deref` means we should deref the `Arc<Enum>` to access `Enum`.
///     new "foo.Integer" PyInteger => Integer(deref IntegerType),
/// }
/// ```
#[proc_macro]
pub fn pyclass_dispatch(input: TokenStream) -> TokenStream {
    match pyclass_dispatch::expand(input.into()) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

/// Builds a customization protocol checking.
///
/// Note: you can access to attribute result using `protocol` variable.
///
/// For example:
/// ```ignore
/// rapidquery_macros::cust_protocol! {
///     if let Some(protocol) = obj.__serializer__
///         && /* condition */
///     {
///         /* OK */
///     } else {
///         /* ERR */
///     }
/// }
/// ```
///
/// becomes:
/// ```ignore
/// unsafe {
///     const PROTOCOL: &'static std::ffi::CStr = c"__serializer__";
///
///     let result = {
///         // Uses pyo3::ffi to get attribute
///     };
///
///     if let Some(protocol) = result {
///         if /* condition */ {
///             /* OK */
///         } else {
///             /* ERR */
///         }
///     }
/// }
/// ```
#[proc_macro]
pub fn cust_protocol(input: TokenStream) -> TokenStream {
    match cust_protocol::expand(input.into()) {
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
