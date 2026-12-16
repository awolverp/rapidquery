//! SQL literal value and serializer tag AST types.
//!
//! [`Value`] pairs a Python object (`PyObject`) with a [`ValueSerializer`]
//! describing how it should be rendered in non-parameterized SQL; parameterized
//! queries ignore [`ValueSerializer`] and bind [`Value::object`] directly.

use rapidquery_internal::pyutils;

/// PyObject value kind. Helpful to detect related serializer to serialize object.
#[derive(Debug, Clone)]
pub enum ValueSerializer {
    Integer,
    Float,
    Boolean,
    String,
    Uuid,
    Bytes,
    Bit,
    Json,
    Date,
    Time,
    Datetime,
    Unspecified,
    Array(Box<ValueSerializer>),
    Custom(pyutils::PyObject),
}

impl PartialEq for ValueSerializer {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Integer, Self::Integer) => true,
            (Self::Float, Self::Float) => true,
            (Self::Boolean, Self::Boolean) => true,
            (Self::String, Self::String) => true,
            (Self::Uuid, Self::Uuid) => true,
            (Self::Bytes, Self::Bytes) => true,
            (Self::Bit, Self::Bit) => true,
            (Self::Json, Self::Json) => true,
            (Self::Date, Self::Date) => true,
            (Self::Time, Self::Time) => true,
            (Self::Datetime, Self::Datetime) => true,
            (Self::Unspecified, Self::Unspecified) => true,
            (Self::Array(x), Self::Array(y)) => x.eq(y),
            (Self::Custom(x), Self::Custom(y)) => {
                // While Custom wraps functions,
                // we can use identity to check equality,
                // and we don't need Python `==`.
                x.as_ptr() == y.as_ptr()
            }
            _ => false,
        }
    }
}
impl Eq for ValueSerializer {}

/// Python object plus the serializer that turns it into a SQL literal.
///
/// Parameterized SQL binds [`Self::object`] and ignores the serializer.
/// Raw SQL runs the serializer. Python `None` becomes `NULL`.
///
/// # Note
/// GIL should be attached while cloning this type.
#[derive(Debug, Clone)]
pub struct Value {
    pub object: pyutils::PyObject,
    pub ser: ValueSerializer,
}

impl Value {
    /// Expression precedence
    #[inline(always)]
    pub fn precedence(&self) -> u8 {
        0
    }

    /// Performs Python `==`
    pub fn python_eq(&self, py: pyo3::Python<'_>, other: &Self) -> pyo3::PyResult<bool> {
        use pyo3::types::PyAnyMethods;

        if self.ser != other.ser {
            return Ok(false);
        }
        self.object.bind(py).eq(&other.object)
    }
}
