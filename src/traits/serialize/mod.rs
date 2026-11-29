//! Serialize trait & functions

use rapidquery_internal::json;
use rapidquery_internal::pyutils;
use rapidquery_internal::write::RqWrite;

use crate::ast::expr::ValueSerializer;
use crate::dialects;
use crate::error;

mod functions;

pub trait Serialize: Sized {
    fn serialize<W: RqWrite>(
        &self,
        dialect: &dialects::Dialect,
        object: &pyutils::BoundObject<'_>,
        out: &mut W,
    ) -> Result<(), error::Error>;
}

impl Serialize for ValueSerializer {
    fn serialize<W: RqWrite>(
        &self,
        dialect: &dialects::Dialect,
        object: &pyutils::BoundObject<'_>,
        out: &mut W,
    ) -> Result<(), error::Error> {
        let py = object.py();
        let ptr = object.as_ptr();

        unsafe {
            match self {
                Self::Integer => functions::write_integer(py, ptr, out).map_err(Into::into),
                Self::Float => functions::write_float(py, ptr, out).map_err(Into::into),
                Self::Boolean => functions::write_bool(py, ptr, dialect, out).map_err(Into::into),
                Self::String => functions::write_str(py, ptr, dialect, out).map_err(Into::into),
                Self::Uuid => functions::write_uuid(py, ptr, dialect, out),
                Self::Bytes => functions::write_bytes(py, ptr, dialect, out).map_err(Into::into),
                Self::Bit => functions::write_bit(py, ptr, dialect, out),
                Self::Json => functions::write_json(py, ptr, dialect, out).map_err(Into::into),
                Self::Date => functions::write_date(py, ptr, dialect, out),
                Self::Time => functions::write_time(py, ptr, dialect, out),
                Self::Datetime => functions::write_datetime(py, ptr, dialect, out),
                Self::Unspecified => {
                    let text = functions::pyobject_string(py, ptr)?;
                    out.write_str(&text);
                    Ok(())
                }
                Self::Array(element) => {
                    functions::write_array(py, ptr, dialect, element.as_ref(), out)
                }
                Self::Custom(s) => {
                    functions::write_custom(py, ptr, dialect, s, object, out).map_err(Into::into)
                }
            }
        }
    }
}

pub fn infer_value_serializer(
    bound: &pyutils::BoundObject,
) -> Result<ValueSerializer, error::Error> {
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
            return Ok(ValueSerializer::Boolean);
        }

        // float / decimal -> Float
        if pyo3::ffi::PyFloat_CheckExact(object_ptr) == 1
            || object_type_ptr == crate::typeref::STD_DECIMAL_TYPE
        {
            return Ok(ValueSerializer::Float);
        }

        // int/enum.IntEnum -> Integer
        if pyo3::ffi::PyLong_Check(object_ptr) == 1 {
            return Ok(ValueSerializer::Integer);
        }

        // str/enum.StrEnum -> String
        if pyo3::ffi::PyUnicode_Check(object_ptr) == 1 {
            return Ok(ValueSerializer::String);
        }

        // bytes -> Bytes
        if pyo3::ffi::PyBytes_CheckExact(object_ptr) == 1 {
            return Ok(ValueSerializer::Bytes);
        }

        // date -> Date
        if object_type_ptr == crate::typeref::STD_DATE_TYPE {
            return Ok(ValueSerializer::Date);
        }

        // time -> Time
        if object_type_ptr == crate::typeref::STD_TIME_TYPE {
            return Ok(ValueSerializer::Time);
        }

        // datetime -> Datetime
        if object_type_ptr == crate::typeref::STD_DATETIME_TYPE {
            return Ok(ValueSerializer::Datetime);
        }

        // UUID -> Uuid
        if object_type_ptr == crate::typeref::STD_UUID_TYPE {
            return Ok(ValueSerializer::Uuid);
        }

        // list/dict -> Json
        if (pyo3::ffi::PyList_CheckExact(object_ptr) == 1
            || pyo3::ffi::PyDict_CheckExact(object_ptr) == 1)
            && json::dumps(bound.clone(), |_| {}).is_ok()
        {
            return Ok(ValueSerializer::Json);
        }
    }

    // * -> Unspecified
    Ok(ValueSerializer::Unspecified)
}
