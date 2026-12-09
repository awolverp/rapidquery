//! PyO3 wrappers for value serializers.

use rapidquery_internal::pyutils;

use crate::ast::expr;
use crate::error;

rapidquery_macros::pyclass_dispatch! {
    #[module = "rapidquery.serializers"]
    #[derive(Debug, Clone)]
    #[pyo3(generic)]
    pub struct PySerializer(expr::ValueSerializer) {
        new PyIntegerSerializer => Integer,
        new PyFloatSerializer => Float,
        new PyBooleanSerializer => Boolean,
        new PyStringSerializer => String,
        new PyUuidSerializer => Uuid,
        new PyBytesSerializer => Bytes,
        new PyBitSerializer => Bit,
        new PyJsonSerializer => Json,
        new PyDateSerializer => Date,
        new PyTimeSerializer => Time,
        new PyDatetimeSerializer => Datetime,
        new PyUnspecifiedSerializer => Unspecified,
        PyArraySerializer => Array(Box<expr::ValueSerializer>),
        PyCustomSerializer => Custom(pyutils::PyObject),
    }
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
        Self::init(element)
    }

    /// Returns the serializer used for each array element.
    #[getter]
    fn get_element(slf: pyo3::PyRef<'_, Self>) -> expr::ValueSerializer {
        (**Self::to_inner(&slf)).clone()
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

        Ok(Self::init(function))
    }

    /// The callable passed to the constructor.
    #[getter]
    fn get_function(slf: pyo3::PyRef<'_, Self>) -> pyutils::PyObject {
        Self::to_inner(&slf).clone()
    }
}
