use rapidquery_internal::pyutils;

use crate::ast::expr;
use crate::error;

rapidquery_macros::pyclass_dispatch! {
    #[derive(Debug, Clone)]
    generic "rapidquery.dialect.Dialect" PySerializer(expr::ValueSerializer),

    #[derive(Debug, Clone)]
    new "rapidquery.dialect.IntegerSerializer" PyIntegerSerializer => Integer,
    #[derive(Debug, Clone)]
    new "rapidquery.dialect.FloatSerializer" PyFloatSerializer => Float,
    #[derive(Debug, Clone)]
    new "rapidquery.dialect.BooleanSerializer" PyBooleanSerializer => Boolean,
    #[derive(Debug, Clone)]
    new "rapidquery.dialect.StringSerializer" PyStringSerializer => String,
    #[derive(Debug, Clone)]
    new "rapidquery.dialect.UuidSerializer" PyUuidSerializer => Uuid,
    #[derive(Debug, Clone)]
    new "rapidquery.dialect.BytesSerializer" PyBytesSerializer => Bytes,
    #[derive(Debug, Clone)]
    new "rapidquery.dialect.BitSerializer" PyBitSerializer => Bit,
    #[derive(Debug, Clone)]
    new "rapidquery.dialect.JsonSerializer" PyJsonSerializer => Json,
    #[derive(Debug, Clone)]
    new "rapidquery.dialect.DateSerializer" PyDateSerializer => Date,
    #[derive(Debug, Clone)]
    new "rapidquery.dialect.TimeSerializer" PyTimeSerializer => Time,
    #[derive(Debug, Clone)]
    new "rapidquery.dialect.DatetimeSerializer" PyDatetimeSerializer => Datetime,
    #[derive(Debug, Clone)]
    new "rapidquery.dialect.UnspecifiedSerializer" PyUnspecifiedSerializer => Unspecified,
    #[derive(Debug, Clone)]
    "rapidquery.dialect.ArraySerializer" PyArraySerializer => Array,
    #[derive(Debug, Clone)]
    "rapidquery.dialect.CustomSerializer" PyCustomSerializer => Custom,
}

#[pyo3::pymethods]
impl PySerializer {
    /// Renders `object` as a SQL literal for `dialect`.
    fn serialize(
        &self,
        dialect: pyo3::Bound<'_, super::dialect::PyDialect>,
        object: pyutils::BoundObject<'_>,
    ) -> Result<String, error::Error> {
        use crate::serializer::Serialize;

        let mut buf = String::new();
        self.0.serialize(dialect.get().as_ref(), &object, &mut buf)?;
        Ok(buf)
    }

    fn __repr__(slf: pyo3::PyRef<'_, Self>) -> String {
        format!("{}()", unsafe { pyutils::get_type_name(slf.py(), slf.as_ptr()) })
    }
}

#[pyo3::pymethods]
impl PyArraySerializer {
    #[new]
    fn __new__(element: pyo3::Bound<'_, PySerializer>) -> pyo3::PyClassInitializer<Self> {
        let element = Box::new(element.get().0.clone());
        let inner = expr::ValueSerializer::Array(element);
        pyo3::PyClassInitializer::from(PySerializer(inner)).add_subclass(Self)
    }

    /// Returns the serializer used for each array element.
    #[getter]
    fn get_element(slf: pyo3::PyRef<'_, Self>) -> pyo3::PyResult<expr::ValueSerializer> {
        let base = slf.as_super();
        match &base.0 {
            expr::ValueSerializer::Array(element) => Ok((**element).clone()),
            _ => unsafe { std::hint::unreachable_unchecked() },
        }
    }

    fn __repr__(slf: pyo3::PyRef<'_, Self>) -> String {
        format!("{}(...)", unsafe { pyutils::get_type_name(slf.py(), slf.as_ptr()) })
    }
}

#[pyo3::pymethods]
impl PyCustomSerializer {
    /// Build a serializer. `function(dialect, object)` must return `str`.
    #[new]
    fn __new__(function: pyutils::PyObject) -> pyo3::PyResult<pyo3::PyClassInitializer<Self>> {
        unsafe {
            if pyo3::ffi::PyCallable_Check(function.as_ptr()) != 1 {
                return Err(pyo3::exceptions::PyTypeError::new_err(
                    "expected Callable for function",
                ));
            }
        }

        let inner = expr::ValueSerializer::Custom(function);
        Ok(pyo3::PyClassInitializer::from(PySerializer(inner)).add_subclass(Self))
    }

    /// The callable passed to the constructor.
    #[getter]
    fn get_function(slf: pyo3::PyRef<'_, Self>) -> pyutils::PyObject {
        let base = slf.as_super();
        match &base.0 {
            expr::ValueSerializer::Custom(function) => function.clone(),
            _ => unsafe { std::hint::unreachable_unchecked() },
        }
    }

    fn __repr__(slf: pyo3::PyRef<'_, Self>) -> String {
        format!("{}(...)", unsafe { pyutils::get_type_name(slf.py(), slf.as_ptr()) })
    }
}

macro_rules! map_into_pyobject {
    (
        $self:expr,
        $py:expr,
        $($name:ident => $type:path,)+
    ) => {
        match $self {
            $(
                Self::$name { .. } => {
                    pyo3::Bound::new($py, pyo3::PyClassInitializer::from(PySerializer($self)).add_subclass($type))
                        .map(pyo3::Bound::into_any)
                }
            )+
        }
    };
}

impl<'py> pyo3::IntoPyObject<'py> for expr::ValueSerializer {
    type Target = pyo3::PyAny;
    type Output = pyo3::Bound<'py, Self::Target>;
    type Error = pyo3::PyErr;

    fn into_pyobject(self, py: pyo3::prelude::Python<'py>) -> Result<Self::Output, Self::Error> {
        map_into_pyobject!(
            self,
            py,
            Integer => PyIntegerSerializer,
            Float => PyFloatSerializer,
            Boolean => PyBooleanSerializer,
            String => PyStringSerializer,
            Uuid => PyUuidSerializer,
            Bytes => PyBytesSerializer,
            Bit => PyBitSerializer,
            Json => PyJsonSerializer,
            Date => PyDateSerializer,
            Time => PyTimeSerializer,
            Datetime => PyDatetimeSerializer,
            Unspecified => PyUnspecifiedSerializer,
            Array => PyArraySerializer,
            Custom => PyCustomSerializer,
        )
    }
}

#[pyo3::pymodule(name = "serializer", gil_used = false)]
pub mod serializer_mod {
    #[pymodule_export]
    use super::PyBitSerializer;
    #[pymodule_export]
    use super::PyBooleanSerializer;
    #[pymodule_export]
    use super::PyBytesSerializer;
    #[pymodule_export]
    use super::PyCustomSerializer;
    #[pymodule_export]
    use super::PyDateSerializer;
    #[pymodule_export]
    use super::PyDatetimeSerializer;
    #[pymodule_export]
    use super::PyFloatSerializer;
    #[pymodule_export]
    use super::PyIntegerSerializer;
    #[pymodule_export]
    use super::PyJsonSerializer;
    #[pymodule_export]
    use super::PySerializer;
    #[pymodule_export]
    use super::PyStringSerializer;
    #[pymodule_export]
    use super::PyTimeSerializer;
    #[pymodule_export]
    use super::PyUnspecifiedSerializer;
    #[pymodule_export]
    use super::PyUuidSerializer;
}
