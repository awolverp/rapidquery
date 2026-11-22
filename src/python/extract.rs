use rapidquery_internal::pyutils;

use crate::ast::data_type;
use crate::error;

pub struct DataTypeExtractor(data_type::DataType);

impl From<DataTypeExtractor> for data_type::DataType {
    #[inline(always)]
    fn from(value: DataTypeExtractor) -> Self {
        value.0
    }
}

impl<'a, 'py> pyo3::FromPyObject<'a, 'py> for DataTypeExtractor {
    type Error = error::ExtractError;

    fn extract(
        obj: pyo3::prelude::Borrowed<'a, 'py, pyo3::prelude::PyAny>,
    ) -> Result<Self, Self::Error> {
        unsafe {
            if pyo3::ffi::PyUnicode_Check(obj.as_ptr()) == 1 {
                let buf = pyutils::borrow_py_str_buffer(obj.py(), obj.as_ptr())?;
                return Ok(Self(data_type::DataType::from(buf)));
            }
        }

        rapidquery_macros::cust_protocol! {
            if let Some(protocol) = obj.__data_type__
                && pyo3::ffi::PyUnicode_CheckExact(protocol.as_ptr()) == 1
            {
                let buf = pyutils::borrow_py_str_buffer(protocol.py(), protocol.as_ptr())?;
                return Ok(Self(data_type::DataType::from(buf)));
            } else {
                return Err(
                    error::ExtractError::protocol_type_mismatch(
                        "__serializer__", "str", pyutils::get_type_name(protocol.py(), protocol.as_ptr())
                    )
                );
            }
        }

        Err(error::ExtractError::type_mismatch("str", unsafe {
            pyutils::get_type_name(obj.py(), obj.as_ptr())
        }))
    }
}
