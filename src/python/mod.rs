mod error;

pub mod from_pyobject;

pub mod dialect;
pub mod expr;
pub mod serializer;

// Python modules

#[pyo3::pymodule(name = "dialect", gil_used = false)]
pub mod dialect_mod {
    use super::dialect;

    #[pymodule_export]
    use dialect::PyDialect;
    #[pymodule_export]
    use dialect::PyDuckDB;
    #[pymodule_export]
    use dialect::PyMsSQL;
    #[pymodule_export]
    use dialect::PyMySQL;
    #[pymodule_export]
    use dialect::PyOracle;
    #[pymodule_export]
    use dialect::PyPostgreSQL;
    #[pymodule_export]
    use dialect::PySQLite;
}

#[pyo3::pymodule(name = "serializer", gil_used = false)]
pub mod serializer_mod {
    use super::serializer;

    #[pymodule_export]
    use serializer::PyArraySerializer;
    #[pymodule_export]
    use serializer::PyBitSerializer;
    #[pymodule_export]
    use serializer::PyBooleanSerializer;
    #[pymodule_export]
    use serializer::PyBytesSerializer;
    #[pymodule_export]
    use serializer::PyCustomSerializer;
    #[pymodule_export]
    use serializer::PyDateSerializer;
    #[pymodule_export]
    use serializer::PyDatetimeSerializer;
    #[pymodule_export]
    use serializer::PyFloatSerializer;
    #[pymodule_export]
    use serializer::PyIntegerSerializer;
    #[pymodule_export]
    use serializer::PyJsonSerializer;
    #[pymodule_export]
    use serializer::PySerializer;
    #[pymodule_export]
    use serializer::PyStringSerializer;
    #[pymodule_export]
    use serializer::PyTimeSerializer;
    #[pymodule_export]
    use serializer::PyUnspecifiedSerializer;
    #[pymodule_export]
    use serializer::PyUuidSerializer;
}

#[pyo3::pymodule(name = "expr", gil_used = false)]
pub mod expr_mod {
    use super::expr;

    #[pymodule_export]
    use expr::PyAsterisk;
    #[pymodule_export]
    use expr::PyBetween;
    #[pymodule_export]
    use expr::PyBinary;
    #[pymodule_export]
    use expr::PyCase;
    #[pymodule_export]
    use expr::PyCast;
    #[pymodule_export]
    use expr::PyCustom;
    #[pymodule_export]
    use expr::PyExpr;
    #[pymodule_export]
    use expr::PyFunction;
    #[pymodule_export]
    use expr::PyIdent;
    #[pymodule_export]
    use expr::PyIsDistinctFrom;
    #[pymodule_export]
    use expr::PyIsEqual;
    #[pymodule_export]
    use expr::PyIsIn;
    #[pymodule_export]
    use expr::PyLike;
    #[pymodule_export]
    use expr::PyTrim;
    #[pymodule_export]
    use expr::PyTuple;
    #[pymodule_export]
    use expr::PyUnary;
    #[pymodule_export]
    use expr::PyUnquote;
    #[pymodule_export]
    use expr::PyValue;
}
