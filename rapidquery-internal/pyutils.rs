//! PyO3 shortcuts and helpers

/// Type alias for `pyo3::Py<pyo3::PyAny>`
pub type PyObject = pyo3::Py<pyo3::PyAny>;

/// Type alias for `pyo3::Bound<'a, pyo3::PyAny>`
pub type BoundObject<'a> = pyo3::Bound<'a, pyo3::PyAny>;

/// Type alias for `&'a pyo3::Bound<'a, pyo3::types::PyTuple>`.
/// Use it directly as `*args` argument type.
pub type ArgsType<'a> = &'a pyo3::Bound<'a, pyo3::types::PyTuple>;

/// Type alias for `&'a pyo3::Bound<'a, pyo3::types::PyDict>`.
/// Use it directly as `**kwds` argument type.
pub type KwdsType<'a> = &'a pyo3::Bound<'a, pyo3::types::PyDict>;

/// An extractor for PyO3 arguments, which is `Maybe::Undefined` by default,
/// and will be `Maybe::Defined` when user explicitly passes the specified argument.
#[derive(Default)]
pub enum Maybe<T> {
    #[default]
    Undefined,
    Defined(T),
}

impl<T> Maybe<T> {
    /// Consumes `self` and returns [`Option`]
    #[inline(always)]
    pub fn ok(self) -> Option<T> {
        match self {
            Self::Defined(x) => Some(x),
            Self::Undefined => None,
        }
    }
}

impl<'a, 'py, T> pyo3::FromPyObject<'a, 'py> for Maybe<T>
where
    T: pyo3::FromPyObject<'a, 'py>,
{
    type Error = <T as pyo3::FromPyObject<'a, 'py>>::Error;

    #[inline(always)]
    fn extract(
        obj: pyo3::prelude::Borrowed<'a, 'py, pyo3::prelude::PyAny>,
    ) -> Result<Self, Self::Error> {
        T::extract(obj).map(Maybe::Defined)
    }
}

/// Borrow the cached UTF-8 buffer of a Python `str`.
///
/// # Safety
///
/// `ptr` must be a live unicode object (`PyUnicode_Check` / exact). The
/// returned slice is valid until that object is mutated or the GIL is
/// released. The GIL must be held (`py`).
#[inline]
pub unsafe fn borrow_py_str_buffer<'a>(
    py: pyo3::Python<'_>,
    ptr: *mut pyo3::ffi::PyObject,
) -> pyo3::PyResult<&'a str> {
    let mut size: pyo3::ffi::Py_ssize_t = 0;
    let data = pyo3::ffi::PyUnicode_AsUTF8AndSize(ptr, &mut size);
    if data.is_null() || size < 0 {
        Err(pyo3::PyErr::fetch(py))
    } else {
        // SAFETY: `PyUnicode_AsUTF8AndSize` returns UTF-8; `size` is the byte
        // length. The pointer is non-null on the success path.
        Ok(std::str::from_utf8_unchecked(std::slice::from_raw_parts(
            data as *const u8,
            size as usize,
        )))
    }
}

/// Fully-qualified type name of `obj` (`int`, `rapidquery._core.dialect.PostgreSQL`, …).
///
/// Returns `"<unknown>"` if `Py_TYPE` is null or the name lookup fails.
///
/// # Safety
///
/// `obj` must be a valid, non-null `PyObject*` (a borrowed `Bound<PyAny>`
/// pointer is fine). The GIL must be held (`py`).
#[inline]
pub unsafe fn get_type_name<'a>(py: pyo3::Python<'a>, obj: *mut pyo3::ffi::PyObject) -> String {
    use pyo3::types::PyStringMethods;
    use pyo3::types::PyTypeMethods;

    let type_ = pyo3::ffi::Py_TYPE(obj);

    if type_.is_null() {
        String::from("<unknown>")
    } else {
        let obj = pyo3::types::PyType::from_borrowed_type_ptr(py, type_);

        obj.fully_qualified_name()
            .map(|x| x.to_string_lossy().into_owned())
            .unwrap_or_else(|_| String::from("<unknown>"))
    }
}

/// Gets the Python builtin value `None` as [`pyo3::Bound<'_, pyo3::PyAny>`].
#[inline]
pub fn new_pynone<'py>(py: pyo3::Python<'py>) -> pyo3::Bound<'py, pyo3::PyAny> {
    unsafe { pyo3::Bound::from_borrowed_ptr(py, pyo3::ffi::Py_None()) }
}

/// Converts iterators into PyTuple using pyo3 FFI.
///
/// If we create a temporary `Vec<T>` and return, pyo3 itself is responsible
/// to convert it to PyList, which has `O(2n)` overhead. With `iterator_to_tuple`
/// we can directly convert everything into *PyTuple*.
///
/// See also [`iterator_to_list`].
///
/// # Safety
/// The items returned by the iterator must be owned, not borrowed.
#[inline]
pub unsafe fn iterator_to_tuple<
    'py,
    I: Iterator<Item = pyo3::PyResult<*mut pyo3::ffi::PyObject>>,
>(
    py: pyo3::Python<'py>,
    len: isize,
    iter: I,
) -> pyo3::PyResult<pyo3::Bound<'py, pyo3::PyAny>> {
    let tuple = pyo3::ffi::PyTuple_New(len);

    for (ix, item) in iter.enumerate() {
        match item {
            Ok(ptr) => {
                pyo3::ffi::PyTuple_SetItem(tuple, ix as isize, ptr);
            }
            Err(err) => {
                pyo3::ffi::Py_DECREF(tuple);
                return Err(err);
            }
        }
    }

    Ok(pyo3::Bound::from_owned_ptr(py, tuple))
}

/// Converts iterators into PyList using pyo3 FFI.
///
/// If we create a temporary `Vec<T>` and return, pyo3 itself is responsible
/// to convert it to PyList, which has `O(2n)` overhead. With `iterator_to_list`
/// we can directly convert everything into *PyList*.
///
/// See also [`iterator_to_tuple`].
///
/// # Safety
/// The items returned by the iterator must be owned, not borrowed.
#[inline]
pub unsafe fn iterator_to_list<
    'py,
    I: Iterator<Item = pyo3::PyResult<*mut pyo3::ffi::PyObject>>,
>(
    py: pyo3::Python<'py>,
    len: isize,
    iter: I,
) -> pyo3::PyResult<pyo3::Bound<'py, pyo3::PyAny>> {
    let list = pyo3::ffi::PyList_New(len);

    for (ix, item) in iter.enumerate() {
        match item {
            Ok(ptr) => {
                pyo3::ffi::PyList_SetItem(list, ix as isize, ptr);
            }
            Err(err) => {
                pyo3::ffi::Py_DECREF(list);
                return Err(err);
            }
        }
    }

    Ok(pyo3::Bound::from_owned_ptr(py, list))
}
