//! PyO3 bindings and `rapidquery._core` submodule definitions.

mod error;

pub mod from_pyobject;

pub mod ddl;
pub mod dialects;
pub mod expr;
pub mod serializers;

// Python modules

#[pyo3::pymodule(name = "exceptions", gil_used = false)]
pub mod exceptions_mod {
    use super::error;

    #[pymodule_export]
    use error::RapidqueryError;
    #[pymodule_export]
    use error::SerializeError;
    #[pymodule_export]
    use error::WriteSQLError;
}

#[pyo3::pymodule(name = "dialects", gil_used = false)]
pub mod dialects_mod {
    use super::dialects;

    #[pymodule_export]
    use dialects::PyDialect;
    #[pymodule_export]
    use dialects::PyDuckDB;
    #[pymodule_export]
    use dialects::PyMsSQL;
    #[pymodule_export]
    use dialects::PyMySQL;
    #[pymodule_export]
    use dialects::PyOracle;
    #[pymodule_export]
    use dialects::PyPostgreSQL;
    #[pymodule_export]
    use dialects::PySQLite;
}

#[pyo3::pymodule(name = "serializers", gil_used = false)]
pub mod serializers_mod {
    use super::serializers;

    #[pymodule_export]
    use serializers::PyArraySerializer;
    #[pymodule_export]
    use serializers::PyBitSerializer;
    #[pymodule_export]
    use serializers::PyBooleanSerializer;
    #[pymodule_export]
    use serializers::PyBytesSerializer;
    #[pymodule_export]
    use serializers::PyCustomSerializer;
    #[pymodule_export]
    use serializers::PyDateSerializer;
    #[pymodule_export]
    use serializers::PyDatetimeSerializer;
    #[pymodule_export]
    use serializers::PyFloatSerializer;
    #[pymodule_export]
    use serializers::PyIntegerSerializer;
    #[pymodule_export]
    use serializers::PyJsonSerializer;
    #[pymodule_export]
    use serializers::PySerializer;
    #[pymodule_export]
    use serializers::PyStringSerializer;
    #[pymodule_export]
    use serializers::PyTimeSerializer;
    #[pymodule_export]
    use serializers::PyUnspecifiedSerializer;
    #[pymodule_export]
    use serializers::PyUuidSerializer;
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

#[pyo3::pymodule(name = "ddl", gil_used = false)]
pub mod ddl_mod {
    use super::ddl;

    #[pymodule_export]
    use ddl::PyDataDefinitionLanguage;

    // Schema
    #[pymodule_export]
    use ddl::PyCreateSchema;
    #[pymodule_export]
    use ddl::PyDropSchema;

    // Index
    #[pymodule_export]
    use ddl::PyAlterIndex;
    #[pymodule_export]
    use ddl::PyAlterIndexRebuild;
    #[pymodule_export]
    use ddl::PyAlterIndexRename;
    #[pymodule_export]
    use ddl::PyCreateIndex;
    #[pymodule_export]
    use ddl::PyDropIndex;
    #[pymodule_export]
    use ddl::PyIndexColumn;

    // Table
    #[pymodule_export]
    use ddl::PyCheckConstraint;
    #[pymodule_export]
    use ddl::PyColumn;
    #[pymodule_export]
    use ddl::PyConstraint;
    #[pymodule_export]
    use ddl::PyCreateTable;
    #[pymodule_export]
    use ddl::PyDropTable;
    #[pymodule_export]
    use ddl::PyForeignKeyConstraint;
    #[pymodule_export]
    use ddl::PyPrimaryKeyConstraint;
    #[pymodule_export]
    use ddl::PyUniqueConstraint;

    // AlterTable
    #[pymodule_export]
    use ddl::PyAlterTable;
    #[pymodule_export]
    use ddl::PyAlterTableAddColumn;
    #[pymodule_export]
    use ddl::PyAlterTableAddConstraint;
    #[pymodule_export]
    use ddl::PyAlterTableDropColumn;
    #[pymodule_export]
    use ddl::PyAlterTableDropConstraint;
    #[pymodule_export]
    use ddl::PyAlterTableRenameColumn;
    #[pymodule_export]
    use ddl::PyAlterTableRenameTable;

    // Type
    #[pymodule_export]
    use ddl::PyAlterType;
    #[pymodule_export]
    use ddl::PyAlterTypeAddValue;
    #[pymodule_export]
    use ddl::PyAlterTypeRename;
    #[pymodule_export]
    use ddl::PyAlterTypeRenameValue;
    #[pymodule_export]
    use ddl::PyCreateType;
    #[pymodule_export]
    use ddl::PyDropType;

    // Sequence
    #[pymodule_export]
    use ddl::PyAlterSequence;
    #[pymodule_export]
    use ddl::PyCreateSequence;
    #[pymodule_export]
    use ddl::PyDropSequence;
}
