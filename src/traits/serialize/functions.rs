use rapidquery_internal::pyutils;
use rapidquery_internal::write::RqWrite;

use crate::dialects;
use crate::error;

/// # Safety
/// `ptr` must be a borrowed, non-null Python object. The GIL must be held.
#[inline(never)]
#[cold]
unsafe fn reject_type(
    py: pyo3::Python<'_>,
    ptr: *mut pyo3::ffi::PyObject,
    serializer_name: &'static str,
    expected: &'static str,
) -> Result<(), error::SerializeError> {
    Err(error::SerializeError::type_mismatch(
        expected,
        pyutils::get_type_name(py, ptr),
        serializer_name,
    ))
}

/// `str(obj)` copied into a Rust `String`.
///
/// # Safety
/// `ptr` must be *borrowed*, non-null, and a valid Python object.
#[inline]
pub(super) unsafe fn pyobject_string(
    py: pyo3::Python<'_>,
    ptr: *mut pyo3::ffi::PyObject,
) -> pyo3::PyResult<String> {
    let s = pyo3::ffi::PyObject_Str(ptr);
    if s.is_null() {
        return Err(pyo3::PyErr::fetch(py));
    }
    let out = pyutils::borrow_py_str_buffer(py, s).map(str::to_owned);
    pyo3::ffi::Py_DECREF(s);
    out
}

#[inline]
pub(super) unsafe fn write_integer<W: RqWrite>(
    py: pyo3::Python<'_>,
    ptr: *mut pyo3::ffi::PyObject,
    out: &mut W,
) -> Result<(), error::SerializeError> {
    if pyo3::ffi::PyLong_Check(ptr) != 1 {
        return reject_type(py, ptr, "IntegerSerializer", "int");
    }

    let mut overflow = 0i32;
    let n = pyo3::ffi::PyLong_AsLongLongAndOverflow(ptr, &mut overflow);

    if overflow != 0 {
        // Fallback to `str(obj)` for very long integers.
        let text = pyobject_string(py, ptr)?;
        out.write_str(&text);
        return Ok(());
    }

    if n == -1 && !pyo3::ffi::PyErr_Occurred().is_null() {
        return Err(pyo3::PyErr::fetch(py).into());
    }

    out.write_int(n);
    Ok(())
}

#[inline]
pub(super) unsafe fn write_float<W: RqWrite>(
    py: pyo3::Python<'_>,
    ptr: *mut pyo3::ffi::PyObject,
    out: &mut W,
) -> Result<(), error::SerializeError> {
    if pyo3::ffi::PyFloat_CheckExact(ptr) == 1 {
        let v = pyo3::ffi::PyFloat_AsDouble(ptr);
        if !v.is_finite() {
            return Err(error::SerializeError::invalid_value(
                "cannot serialize non-finite float",
                format!("{v:?}"),
                "FloatSerializer",
            ));
        }

        out.write_float(v);
        return Ok(());
    }

    if pyo3::ffi::PyLong_CheckExact(ptr) == 1
        || crate::typeref::check_exact(ptr, crate::typeref::STD_DECIMAL_TYPE)
    {
        // Fallback to `str(obj)` for int/decimal.Decimal
        let text = pyobject_string(py, ptr)?;
        out.write_str(&text);
        return Ok(());
    }

    reject_type(py, ptr, "FloatSerializer", "float, int, or decimal.Decimal")
}

#[inline]
pub(super) unsafe fn write_bool<W: RqWrite>(
    py: pyo3::Python<'_>,
    ptr: *mut pyo3::ffi::PyObject,
    cfg: &dialects::Dialect,
    out: &mut W,
) -> Result<(), error::SerializeError> {
    use crate::dialects::DialectExt;
    use crate::dialects::abc::BooleanFormat;

    if pyo3::ffi::PyBool_Check(ptr) == 1 {
        let value = pyo3::ffi::Py_True() == ptr;

        let config = cfg.config();

        match (config.boolean_format, value) {
            (BooleanFormat::Integer, false) => {
                out.write('0');
            }
            (BooleanFormat::Integer, true) => {
                out.write('1');
            }
            (BooleanFormat::Keyword, false) => {
                out.write_str("FALSE");
            }
            (BooleanFormat::Keyword, true) => {
                out.write_str("TRUE");
            }
        }

        return Ok(());
    }

    reject_type(py, ptr, "BooleanSerializer", "bool")
}

#[inline]
pub(super) unsafe fn write_str<W: RqWrite>(
    py: pyo3::Python<'_>,
    ptr: *mut pyo3::ffi::PyObject,
    cfg: &dialects::Dialect,
    out: &mut W,
) -> Result<(), error::SerializeError> {
    use crate::dialects::DialectExt;

    if pyo3::ffi::PyUnicode_Check(ptr) == 1 {
        cfg.write_string_literal(out, pyutils::borrow_py_str_buffer(py, ptr)?);
        Ok(())
    } else {
        reject_type(py, ptr, "StringSerializer", "str")
    }
}

#[inline]
pub(super) unsafe fn write_uuid<W: RqWrite>(
    py: pyo3::Python<'_>,
    ptr: *mut pyo3::ffi::PyObject,
    cfg: &dialects::Dialect,
    out: &mut W,
) -> Result<(), error::Error> {
    use crate::dialects::DialectExt;

    let Some(tmpl) = &cfg.config().uuid else {
        return Err(error::DialectError::unsupported_literal("UUID").into());
    };

    let text = {
        // uuid.UUID
        if crate::typeref::check_exact(ptr, crate::typeref::STD_UUID_TYPE) {
            pyobject_string(py, ptr)?
        }
        // str
        else if pyo3::ffi::PyUnicode_CheckExact(ptr) == 1 {
            let borrowed = pyutils::borrow_py_str_buffer(py, ptr)?;

            uuid::Uuid::try_parse(borrowed)
                .map_err(|e| {
                    error::SerializeError::invalid_value(
                        "invalid string uuid",
                        e.to_string(),
                        "UuidSerializer",
                    )
                })?
                .hyphenated()
                .to_string()
        } else {
            return reject_type(py, ptr, "UuidSerializer", "uuid.UUID or str").map_err(Into::into);
        }
    };

    tmpl.write_to(
        out,
        // no special keys
        |_, out| out.write_str(text.as_str()),
    );
    Ok(())
}

#[inline]
pub(super) unsafe fn write_bytes<W: RqWrite>(
    py: pyo3::Python<'_>,
    ptr: *mut pyo3::ffi::PyObject,
    cfg: &dialects::Dialect,
    out: &mut W,
) -> Result<(), error::SerializeError> {
    use crate::dialects::DialectExt;

    if pyo3::ffi::PyBytes_CheckExact(ptr) == 1 {
        let buf = pyo3::ffi::PyBytes_AsString(ptr) as *const u8;
        let len = pyo3::ffi::PyBytes_Size(ptr) as usize;
        debug_assert!(!buf.is_null());

        cfg.write_bytes(out, std::slice::from_raw_parts(buf, len));
        Ok(())
    } else {
        reject_type(py, ptr, "BytesSerializer", "bytes")
    }
}

pub(super) unsafe fn write_bit<W: RqWrite>(
    py: pyo3::Python<'_>,
    ptr: *mut pyo3::ffi::PyObject,
    cfg: &dialects::Dialect,
    out: &mut W,
) -> Result<(), error::Error> {
    use crate::dialects::DialectExt;

    if pyo3::ffi::PyLong_Check(ptr) != 1 {
        return reject_type(py, ptr, "BitSerializer", "int").map_err(Into::into);
    }

    let mut overflow = 0i32;
    let n = pyo3::ffi::PyLong_AsLongLongAndOverflow(ptr, &mut overflow);

    if overflow != 0 {
        // We cannot accept `bigint`s here
        return Err(error::SerializeError::invalid_value(
            "value is too big",
            pyo3::Bound::from_borrowed_ptr(py, ptr).to_string(),
            "BitSerializer",
        )
        .into());
    }

    if n == -1 && !pyo3::ffi::PyErr_Occurred().is_null() {
        return Err(pyo3::PyErr::fetch(py).into());
    }

    cfg.write_bits(out, n).map_err(Into::into)
}

#[inline]
pub(super) unsafe fn write_json<W: RqWrite>(
    py: pyo3::Python<'_>,
    ptr: *mut pyo3::ffi::PyObject,
    cfg: &dialects::Dialect,
    out: &mut W,
) -> pyo3::PyResult<()> {
    use crate::dialects::DialectExt;

    rapidquery_internal::json::dumps(
        unsafe { pyo3::Bound::from_borrowed_ptr(py, ptr) },
        // write result into `out`
        |text| {
            cfg.write_string_literal(out, text);
        },
    )
}

#[inline]
pub(super) unsafe fn write_date<W: RqWrite>(
    py: pyo3::Python<'_>,
    ptr: *mut pyo3::ffi::PyObject,
    cfg: &dialects::Dialect,
    out: &mut W,
) -> Result<(), error::Error> {
    use crate::dialects::DialectExt;
    use pyo3::types::PyAnyMethods;

    if crate::typeref::check_exact(ptr, crate::typeref::STD_DATE_TYPE) {
        let val: pyo3::Bound<'_, pyo3::types::PyDate> =
            pyo3::Bound::from_borrowed_ptr(py, ptr).cast_into()?;

        cfg.write_chrono(out, dialects::abc::ChronoType::Date(val.extract()?)).map_err(Into::into)
    } else {
        reject_type(py, ptr, "DateSerializer", "datetime.date").map_err(Into::into)
    }
}

pub(super) unsafe fn write_time<W: RqWrite>(
    py: pyo3::Python<'_>,
    ptr: *mut pyo3::ffi::PyObject,
    cfg: &dialects::Dialect,
    out: &mut W,
) -> Result<(), error::Error> {
    use crate::dialects::DialectExt;
    use pyo3::types::PyAnyMethods;

    if crate::typeref::check_exact(ptr, crate::typeref::STD_TIME_TYPE) {
        let val: pyo3::Bound<'_, pyo3::types::PyTime> =
            pyo3::Bound::from_borrowed_ptr(py, ptr).cast_into()?;

        cfg.write_chrono(out, dialects::abc::ChronoType::Time(val.extract()?)).map_err(Into::into)
    } else {
        reject_type(py, ptr, "TimeSerializer", "datetime.time").map_err(Into::into)
    }
}

#[inline]
pub(super) unsafe fn write_datetime<W: RqWrite>(
    py: pyo3::Python<'_>,
    ptr: *mut pyo3::ffi::PyObject,
    cfg: &dialects::Dialect,
    out: &mut W,
) -> Result<(), error::Error> {
    use crate::dialects::DialectExt;
    use chrono::TimeZone;
    use pyo3::types::PyAnyMethods;
    use pyo3::types::PyTzInfoAccess;

    if crate::typeref::check_exact(ptr, crate::typeref::STD_DATETIME_TYPE) {
        let val: pyo3::Bound<'_, pyo3::types::PyDateTime> =
            pyo3::Bound::from_borrowed_ptr(py, ptr).cast_into()?;

        if val.get_tzinfo().is_none() {
            return cfg
                .write_chrono(out, dialects::abc::ChronoType::NaiveDatetime(val.extract()?))
                .map_err(Into::into);
        }

        return cfg
            .write_chrono(out, dialects::abc::ChronoType::AwareDatetime(val.extract()?))
            .map_err(Into::into);
    }

    if pyo3::ffi::PyLong_CheckExact(ptr) == 1 {
        let mut has_overflow: i32 = 0;
        let num = pyo3::ffi::PyLong_AsLongLongAndOverflow(ptr, &mut has_overflow);
        if has_overflow != 0 {
            return Err(error::SerializeError::invalid_value(
                "out of range",
                pyo3::Bound::from_borrowed_ptr(py, ptr).to_string(),
                "DatetimeSerializer",
            )
            .into());
        }

        return match chrono::Utc.timestamp_opt(num, 0) {
            chrono::offset::LocalResult::Single(datetime) => cfg
                .write_chrono(
                    out,
                    dialects::abc::ChronoType::AwareDatetime(datetime.fixed_offset()),
                )
                .map_err(Into::into),

            _ => Err(error::SerializeError::invalid_value(
                "out of range",
                pyo3::Bound::from_borrowed_ptr(py, ptr).to_string(),
                "DatetimeSerializer",
            )
            .into()),
        };
    }

    if pyo3::ffi::PyFloat_CheckExact(ptr) == 1 {
        let num = pyo3::ffi::PyFloat_AsDouble(ptr);
        return match chrono::Utc
            .timestamp_opt(num.trunc() as i64, (num.fract() * 1_000_000_000.0) as u32)
        {
            chrono::offset::LocalResult::Single(datetime) => cfg
                .write_chrono(
                    out,
                    dialects::abc::ChronoType::AwareDatetime(datetime.fixed_offset()),
                )
                .map_err(Into::into),

            _ => Err(error::SerializeError::invalid_value(
                "out of range",
                pyo3::Bound::from_borrowed_ptr(py, ptr).to_string(),
                "DatetimeSerializer",
            )
            .into()),
        };
    }

    reject_type(py, ptr, "DatetimeSerializer", "datetime.datetime").map_err(Into::into)
}

pub(super) unsafe fn write_array<W: RqWrite, S: super::Serialize>(
    py: pyo3::Python<'_>,
    ptr: *mut pyo3::ffi::PyObject,
    dialect: &dialects::Dialect,
    element: &S,
    out: &mut W,
) -> Result<(), error::Error> {
    use crate::dialects::DialectExt;

    let Some(tmpl) = &dialect.config().array else {
        return Err(error::DialectError::unsupported_literal("ARRAY").into());
    };

    let (len, getter): (
        isize,
        unsafe fn(*mut pyo3::ffi::PyObject, isize) -> *mut pyo3::ffi::PyObject,
    ) = {
        // list
        if pyo3::ffi::PyList_CheckExact(ptr) == 1 {
            (pyo3::ffi::PyList_Size(ptr), |p, i| pyo3::ffi::PyList_GetItem(p, i))
        }
        // tuple
        else if pyo3::ffi::PyTuple_CheckExact(ptr) == 1 {
            (pyo3::ffi::PyTuple_Size(ptr), |p, i| pyo3::ffi::PyTuple_GetItem(p, i))
        } else {
            return reject_type(py, ptr, "ArraySerializer", "list or tuple").map_err(Into::into);
        }
    };

    tmpl.write_to_result(
        out,
        // no special keys
        |_, out| {
            for i in 0..len {
                if i > 0 {
                    out.write_str(", ");
                }

                let item = getter(ptr, i);
                if item.is_null() {
                    return Err(pyo3::PyErr::fetch(py).into());
                }
                let borrowed = pyutils::BoundObject::from_borrowed_ptr(py, item);
                element.serialize(dialect, &borrowed, out)?;
            }
            Ok(())
        },
    )
}

pub(super) unsafe fn write_custom<W: RqWrite>(
    py: pyo3::Python<'_>,
    ptr: *mut pyo3::ffi::PyObject,
    dialect: &dialects::Dialect,
    function: &pyo3::Py<pyo3::PyAny>,
    object: &pyutils::BoundObject<'_>,
    out: &mut W,
) -> Result<(), error::SerializeError> {
    let _ = ptr;

    let output = function.call1(py, (*dialect, object))?;
    if pyo3::ffi::PyUnicode_CheckExact(output.as_ptr()) != 1 {
        return reject_type(py, output.as_ptr(), "CustomSerializer", "str");
    }

    out.write_str(pyutils::borrow_py_str_buffer(py, output.as_ptr())?);
    Ok(())
}
