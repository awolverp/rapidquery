//! Serialize trait & functions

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
