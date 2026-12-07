//! PyO3 wrappers for value serializers.

use rapidquery_internal::pyutils;

use crate::ast::expr;
use crate::error;

rapidquery_macros::pyclass_dispatch! {
    #[derive(Debug, Clone)]
    generic "rapidquery.serializers.Serializer" PySerializer(expr::ValueSerializer),

    #[derive(Debug, Clone)]
    new "rapidquery.serializers.IntegerSerializer" PyIntegerSerializer => expr::ValueSerializer::Integer,
    #[derive(Debug, Clone)]
    new "rapidquery.serializers.FloatSerializer" PyFloatSerializer => expr::ValueSerializer::Float,
    #[derive(Debug, Clone)]
    new "rapidquery.serializers.BooleanSerializer" PyBooleanSerializer => expr::ValueSerializer::Boolean,
    #[derive(Debug, Clone)]
    new "rapidquery.serializers.StringSerializer" PyStringSerializer => expr::ValueSerializer::String,
    #[derive(Debug, Clone)]
    new "rapidquery.serializers.UuidSerializer" PyUuidSerializer => expr::ValueSerializer::Uuid,
    #[derive(Debug, Clone)]
    new "rapidquery.serializers.BytesSerializer" PyBytesSerializer => expr::ValueSerializer::Bytes,
    #[derive(Debug, Clone)]
    new "rapidquery.serializers.BitSerializer" PyBitSerializer => expr::ValueSerializer::Bit,
    #[derive(Debug, Clone)]
    new "rapidquery.serializers.JsonSerializer" PyJsonSerializer => expr::ValueSerializer::Json,
    #[derive(Debug, Clone)]
    new "rapidquery.serializers.DateSerializer" PyDateSerializer => expr::ValueSerializer::Date,
    #[derive(Debug, Clone)]
    new "rapidquery.serializers.TimeSerializer" PyTimeSerializer => expr::ValueSerializer::Time,
    #[derive(Debug, Clone)]
    new "rapidquery.serializers.DatetimeSerializer" PyDatetimeSerializer => expr::ValueSerializer::Datetime,
    #[derive(Debug, Clone)]
    new "rapidquery.serializers.UnspecifiedSerializer" PyUnspecifiedSerializer => expr::ValueSerializer::Unspecified,
    #[derive(Debug, Clone)]
    "rapidquery.serializers.ArraySerializer" PyArraySerializer => expr::ValueSerializer::Array,
    #[derive(Debug, Clone)]
    "rapidquery.serializers.CustomSerializer" PyCustomSerializer => expr::ValueSerializer::Custom,
}

#[pyo3::pymethods]
impl PySerializer {
    /// Renders `object` as a SQL literal for `dialect`.
    fn serialize(
        &self,
        dialect: pyo3::Bound<'_, super::dialects::PyDialect>,
        object: pyutils::BoundObject<'_>,
    ) -> Result<String, error::Error> {
        use crate::traits::Serialize;

        let mut buf = String::new();
        self.0.serialize(dialect.get().as_ref(), &object, &mut buf)?;
        Ok(buf)
    }

    fn __eq__(&self, other: pyo3::Bound<'_, Self>) -> bool {
        self.0 == other.get().0
    }

    fn __repr__(slf: pyo3::PyRef<'_, Self>) -> pyo3::PyResult<String> {
        use crate::traits::PythonRepr;

        slf.0.python_repr(slf.py()).map(|x| x.into_string())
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
