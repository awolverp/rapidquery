//! Fast PyO3 `FromPyObject` extractors converting Python arguments into AST nodes.

use std::str::FromStr;

use rapidquery_internal::json;
use rapidquery_internal::pyutils;

use crate::ast;
use crate::error;

/// Extract [`ast::data_type::DataType`] from Python `str` or `__data_type__` protocol.
pub struct IntoDataType(pub ast::data_type::DataType);

/// Expression extracted from Python.
///
/// - When `PREFER_IDENT` is `true`, a bare `str` will become an `Ident`.
/// - When `PREFER_TUPLE` is `true`, a bare `list` or `set` will become a `Tuple`.
///
/// Use this for arguments where a string is data. Identifiers still pass through
/// as identifiers.
pub struct IntoExpr<const PREFER_IDENT: bool = false, const PREFER_TUPLE: bool = false>(
    pub ast::expr::Expr,
);

/// Native [`ast::expr::Ident`] extracted from a Python identifier argument.
///
/// Accepts `Ident`, one quoted `str` (including `"*"`), `Unquote`, `Asterisk`,
/// and `type[Asterisk]`. Sequences are rejected.
pub struct IntoIdent(pub ast::expr::Ident);

/// Tries to convert `str` into `T` using [`std::str::FromStr`].
pub struct IntoFromStr<T: std::str::FromStr>(pub T);

/// Native [`ast::ddl::IndexColumn`] extracted from Python.
///
/// Accepts `IndexColumn`, `str` (becomes an `Ident`), or `Expr`.
pub struct IntoIndexColumn(pub ast::ddl::IndexColumn);

/// # Safety
/// `ptr` must be a live, non-null borrowed Python object with the GIL held.
#[cold]
#[inline(never)]
unsafe fn type_mismatch(
    py: pyo3::Python<'_>,
    ptr: *mut pyo3::ffi::PyObject,
    expected: &'static str,
) -> error::Error {
    let got = unsafe { pyutils::get_type_name(py, ptr) };
    error::Error::type_error(format!("expected {expected}, got {got}"))
}

/// # Safety
/// `ptr` must be a live, non-null borrowed Python object with the GIL held.
#[cold]
#[inline(never)]
unsafe fn protocol_type_mismatch(
    py: pyo3::Python<'_>,
    ptr: *mut pyo3::ffi::PyObject,
    attribute: &'static str,
    expected: &'static str,
) -> error::Error {
    let got = unsafe { pyutils::get_type_name(py, ptr) };
    error::Error::type_error(format!("we expects {expected} from {attribute} protocol, got {got}"))
}

impl<'a, 'py> pyo3::FromPyObject<'a, 'py> for IntoDataType {
    type Error = error::Error;

    fn extract(obj: pyo3::prelude::Borrowed<'a, 'py, pyo3::PyAny>) -> error::Result<Self> {
        let ptr = obj.as_ptr();

        unsafe {
            if pyo3::ffi::PyUnicode_Check(ptr) == 1 {
                let buf = pyutils::borrow_py_str_buffer(obj.py(), ptr)?;
                return Ok(Self(ast::data_type::DataType::from(buf)));
            }
        }

        rapidquery_macros::py_protocol! {
            match obj.__data_type__ {
                Some(protocol) if pyo3::ffi::PyUnicode_CheckExact(protocol.as_ptr()) == 1 => {
                    let buf = pyutils::borrow_py_str_buffer(protocol.py(), protocol.as_ptr())?;
                    return Ok(Self(ast::data_type::DataType::from(buf)));
                }
                Some(protocol) => {
                    return Err(protocol_type_mismatch(
                        protocol.py(),
                        protocol.as_ptr(),
                        "__data_type__",
                        "str",
                    ));
                }
            }
        }

        Err(unsafe { type_mismatch(obj.py(), ptr, "str") })
    }
}

/// `true` when `obj` is `Asterisk` or `type[Asterisk]`.
#[inline]
unsafe fn is_asterisk(obj: *mut pyo3::ffi::PyObject) -> bool {
    let type_ptr = if pyo3::ffi::PyType_CheckExact(obj) == 1 {
        obj.cast::<pyo3::ffi::PyTypeObject>()
    } else {
        pyo3::ffi::Py_TYPE(obj)
    };
    type_ptr == crate::typeref::ASTERISK_TYPE
}

fn extract_tuple_from_iter<'py>(
    len: usize,
    iter: impl Iterator<Item = pyo3::Bound<'py, pyo3::PyAny>>,
    prefer_ident: bool,
) -> error::Result<ast::expr::Expr> {
    let mut items = Vec::with_capacity(len);
    for item in iter {
        items.push(extract_expr(item.as_borrowed(), prefer_ident, false)?);
    }
    Ok(ast::expr::Expr::new(ast::expr::Tuple(items)))
}

fn extract_expr(
    obj: pyo3::prelude::Borrowed<'_, '_, pyo3::PyAny>,
    prefer_ident: bool,
    prefer_tuple: bool,
) -> error::Result<ast::expr::Expr> {
    let ptr = obj.as_ptr();

    unsafe {
        if crate::typeref::check(ptr, crate::typeref::EXPR_TYPE) {
            let expr = obj.cast_unchecked::<super::expr::PyExpr>();
            return Ok(expr.get().as_ref().clone());
        }

        if crate::typeref::check_exact(ptr, crate::typeref::UNQUOTE_TYPE) {
            let unquote = obj.cast_unchecked::<super::expr::PyUnquote>();
            let part = ast::expr::IdentPart::unquoted(unquote.get().0.as_str())?;
            return Ok(ast::expr::Expr::new(ast::expr::Ident::from(part)));
        }

        if is_asterisk(ptr) {
            return Ok(ast::expr::Expr::new(ast::expr::Ident::from(
                ast::expr::IdentPart::Asterisk,
            )));
        }

        if pyo3::ffi::PyUnicode_CheckExact(ptr) == 1 {
            let s = pyutils::borrow_py_str_buffer(obj.py(), ptr)?;

            // A bare `str` becomes `Ident` when `prefer_ident` is enabled.
            if prefer_ident {
                return ast::expr::Ident::from_str(s).map(ast::expr::Expr::new);
            }

            let val = ast::expr::Value {
                object: obj.as_any().clone().unbind(),
                ser: ast::expr::ValueSerializer::String,
            };
            return Ok(ast::expr::Expr::new(val));
        }

        if pyo3::ffi::PyTuple_CheckExact(ptr) == 1 {
            use pyo3::types::PyTupleMethods;

            let tuple = obj.cast_unchecked::<pyo3::types::PyTuple>();
            return extract_tuple_from_iter(tuple.len(), tuple.iter(), prefer_ident);
        }

        if prefer_tuple {
            if pyo3::ffi::PyList_CheckExact(ptr) == 1 {
                use pyo3::types::PyListMethods;

                let list = obj.cast_unchecked::<pyo3::types::PyList>();
                return extract_tuple_from_iter(list.len(), list.iter(), prefer_ident);
            }

            if pyo3::ffi::PySet_CheckExact(ptr) == 1 {
                use pyo3::types::PySetMethods;

                let set = obj.cast_unchecked::<pyo3::types::PySet>();
                return extract_tuple_from_iter(set.len(), set.iter(), prefer_ident);
            }
        }
    }

    rapidquery_macros::py_protocol! {
        match obj.__expr__ {
            Some(protocol)
                if crate::typeref::check(protocol.as_ptr(), crate::typeref::EXPR_TYPE) =>
            {
                let expr = protocol.cast_into_unchecked::<super::expr::PyExpr>();
                return Ok(expr.get().as_ref().clone());
            }
            Some(protocol) => {
                return Err(protocol_type_mismatch(
                    protocol.py(),
                    protocol.as_ptr(),
                    "__expr__",
                    "Expr",
                ));
            }
        }
    }

    let bound = obj.as_any().to_owned();
    let ser = infer_value_serializer(&bound)?;

    let val = ast::expr::Value { object: bound.unbind(), ser };
    Ok(ast::expr::Expr::new(val))
}

pub enum ExtractedIdentArgument {
    Ident(ast::expr::Ident),
    Part(ast::expr::IdentPart),
}

/// Hot-path extract: `str` first, then `Ident` / `Unquote` / `Asterisk`.
pub fn extract_ident_argument(
    obj: pyo3::prelude::Borrowed<'_, '_, pyo3::PyAny>,
) -> error::Result<ExtractedIdentArgument> {
    let ptr = obj.as_ptr();

    unsafe {
        // SAFETY: `ptr` is a live borrowed `PyObject`. Type pointers are
        // interned in `initialize_typeref` before any extractor runs.
        if pyo3::ffi::PyUnicode_CheckExact(ptr) == 1 {
            let s = pyutils::borrow_py_str_buffer(obj.py(), ptr)?;
            let part = ast::expr::IdentPart::quoted(s)?;
            return Ok(ExtractedIdentArgument::Part(part));
        }

        if crate::typeref::check_exact(ptr, crate::typeref::IDENT_TYPE) {
            let expr = obj.cast_unchecked::<super::expr::PyExpr>();

            match expr.get().as_ref().as_ref() {
                ast::expr::ExprData::Ident(ident) => {
                    return Ok(ExtractedIdentArgument::Ident(ident.clone()));
                }
                _ => std::hint::unreachable_unchecked(),
            }
        }

        if crate::typeref::check_exact(ptr, crate::typeref::UNQUOTE_TYPE) {
            let unquote = obj.cast_unchecked::<super::expr::PyUnquote>();
            let part = ast::expr::IdentPart::unquoted(unquote.get().0.as_str())?;
            return Ok(ExtractedIdentArgument::Part(part));
        }

        if is_asterisk(ptr) {
            return Ok(ExtractedIdentArgument::Part(ast::expr::IdentPart::Asterisk));
        }
    }

    rapidquery_macros::py_protocol! {
        match obj.__ident__ {
            Some(protocol)
                if crate::typeref::check(protocol.as_ptr(), crate::typeref::IDENT_TYPE) =>
            {
                let expr = protocol.cast_into_unchecked::<super::expr::PyExpr>();

                match expr.get().as_ref().as_ref() {
                    ast::expr::ExprData::Ident(ident) => {
                        return Ok(ExtractedIdentArgument::Ident(ident.clone()));
                    }
                    _ => std::hint::unreachable_unchecked(),
                }
            }
            Some(protocol) => {
                return Err(protocol_type_mismatch(
                    protocol.py(),
                    protocol.as_ptr(),
                    "__ident__",
                    "Ident",
                ));
            }
        }
    }

    Err(unsafe { type_mismatch(obj.py(), ptr, "part") })
}

impl<'a, 'py, const NAME: bool, const TUPLE: bool> pyo3::FromPyObject<'a, 'py>
    for IntoExpr<NAME, TUPLE>
{
    type Error = error::Error;

    #[inline(always)]
    fn extract(obj: pyo3::prelude::Borrowed<'a, 'py, pyo3::PyAny>) -> error::Result<Self> {
        extract_expr(obj, NAME, TUPLE).map(Self)
    }
}

impl<'a, 'py> pyo3::FromPyObject<'a, 'py> for IntoIdent {
    type Error = error::Error;

    #[inline]
    fn extract(obj: pyo3::prelude::Borrowed<'a, 'py, pyo3::PyAny>) -> error::Result<Self> {
        unsafe {
            // SAFETY: `ptr` is a live borrowed `PyObject`.
            if pyo3::ffi::PyUnicode_CheckExact(obj.as_ptr()) == 1 {
                let s = pyutils::borrow_py_str_buffer(obj.py(), obj.as_ptr())?;
                return ast::expr::Ident::from_str(s).map(Self);
            }
        }

        match extract_ident_argument(obj)? {
            ExtractedIdentArgument::Ident(ident) => Ok(Self(ident)),
            ExtractedIdentArgument::Part(part) => Ok(Self(ast::expr::Ident::from(part))),
        }
    }
}

impl<'a, 'py> pyo3::FromPyObject<'a, 'py> for IntoIndexColumn {
    type Error = error::Error;

    #[inline]
    fn extract(obj: pyo3::prelude::Borrowed<'a, 'py, pyo3::PyAny>) -> error::Result<Self> {
        unsafe {
            if crate::typeref::check_exact(obj.as_ptr(), crate::typeref::DDL_INDEX_COLUMN_TYPE) {
                let col = obj.cast_unchecked::<super::ddl::PyIndexColumn>();
                return Ok(Self(col.get().0.clone()));
            }
        }

        let expr = extract_expr(obj, true, false)?;
        Ok(Self(ast::ddl::IndexColumn { column: expr, order: ast::ddl::Order::Asc }))
    }
}

impl<'a, 'py, T: std::str::FromStr> pyo3::FromPyObject<'a, 'py> for IntoFromStr<T> {
    type Error = error::Error;

    #[inline]
    fn extract(obj: pyo3::prelude::Borrowed<'a, 'py, pyo3::PyAny>) -> error::Result<Self> {
        let ptr = obj.as_ptr();

        unsafe {
            // SAFETY: `ptr` is a live borrowed `PyObject`.
            if pyo3::ffi::PyUnicode_CheckExact(ptr) == 1 {
                let raw = pyutils::borrow_py_str_buffer(obj.py(), ptr)?;
                return T::from_str(raw)
                    .map(Self)
                    .map_err(|_| error::Error::value_error(format!("invalid value: {raw}")));
            }

            Err(type_mismatch(obj.py(), ptr, "str"))
        }
    }
}

pub(super) fn infer_value_serializer(
    bound: &pyutils::BoundObject,
) -> error::Result<ast::expr::ValueSerializer> {
    unsafe {
        let object_ptr = bound.as_ptr();
        let object_type_ptr = pyo3::ffi::Py_TYPE(object_ptr);

        // None / bool -> Boolean
        //
        // Why `None`?
        // Actually we don't use [`Serializer`] on `None` values.
        // So it's not important what [`Serializer`] is.
        // `None` values are handled by [`crate::sql::SqlWriter`]
        if pyo3::ffi::Py_IsNone(object_ptr) == 1 || pyo3::ffi::PyBool_Check(object_ptr) == 1 {
            return Ok(ast::expr::ValueSerializer::Boolean);
        }

        // float / decimal -> Float
        if pyo3::ffi::PyFloat_CheckExact(object_ptr) == 1
            || object_type_ptr == crate::typeref::STD_DECIMAL_TYPE
        {
            return Ok(ast::expr::ValueSerializer::Float);
        }

        // int -> Integer
        if pyo3::ffi::PyLong_CheckExact(object_ptr) == 1 {
            return Ok(ast::expr::ValueSerializer::Integer);
        }

        // str -> String
        if pyo3::ffi::PyUnicode_CheckExact(object_ptr) == 1 {
            return Ok(ast::expr::ValueSerializer::String);
        }

        // bytes -> Bytes
        if pyo3::ffi::PyBytes_CheckExact(object_ptr) == 1 {
            return Ok(ast::expr::ValueSerializer::Bytes);
        }

        // date -> Date
        if object_type_ptr == crate::typeref::STD_DATE_TYPE {
            return Ok(ast::expr::ValueSerializer::Date);
        }

        // time -> Time
        if object_type_ptr == crate::typeref::STD_TIME_TYPE {
            return Ok(ast::expr::ValueSerializer::Time);
        }

        // datetime -> Datetime
        if object_type_ptr == crate::typeref::STD_DATETIME_TYPE {
            return Ok(ast::expr::ValueSerializer::Datetime);
        }

        // UUID -> Uuid
        if object_type_ptr == crate::typeref::STD_UUID_TYPE {
            return Ok(ast::expr::ValueSerializer::Uuid);
        }

        // list/dict -> Json
        if (pyo3::ffi::PyList_CheckExact(object_ptr) == 1
            || pyo3::ffi::PyDict_CheckExact(object_ptr) == 1)
            && json::dumps(bound.clone(), |_| {}).is_ok()
        {
            return Ok(ast::expr::ValueSerializer::Json);
        }

        // TODO: support enum.IntEnum, enum.StrEnum
    }

    rapidquery_macros::py_protocol! {
        match bound.__serializer__ {
            Some(protocol)
                if crate::typeref::check(protocol.as_ptr(), crate::typeref::SERIALIZER_TYPE) =>
            {
                let expr = protocol.cast_into_unchecked::<super::serializers::PySerializer>();
                return Ok(expr.get().as_ref().clone());
            }
            Some(protocol) => {
                return Err(protocol_type_mismatch(
                    protocol.py(),
                    protocol.as_ptr(),
                    "__serializer__",
                    "Serializer",
                ));
            }
        }
    }

    // * -> Unspecified
    Ok(ast::expr::ValueSerializer::Unspecified)
}
