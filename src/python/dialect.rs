use crate::dialect;

rapidquery_macros::pyclass_dispatch! {
    #[derive(Debug, Clone, Copy)]
    "rapidquery.dialect.Dialect" PyDialect(dialect::Dialect),

    #[derive(Debug, Clone, Copy)]
    new "rapidquery.dialect.DuckDB" PyDuckDB => DuckDB(dialect::DuckDB),
    #[derive(Debug, Clone, Copy)]
    new "rapidquery.dialect.MsSQL" PyMsSQL => MsSQL(dialect::MsSQL),
    #[derive(Debug, Clone, Copy)]
    new "rapidquery.dialect.MySQL" PyMySQL => MySQL(dialect::MySQL),
    #[derive(Debug, Clone, Copy)]
    new "rapidquery.dialect.Oracle" PyOracle => Oracle(dialect::Oracle),
    #[derive(Debug, Clone, Copy)]
    new "rapidquery.dialect.PostgreSQL" PyPostgreSQL => PostgreSQL(dialect::PostgreSQL),
    #[derive(Debug, Clone, Copy)]
    new "rapidquery.dialect.SQLite" PySQLite => SQLite(dialect::SQLite),
}

impl<'py> pyo3::IntoPyObject<'py> for dialect::Dialect {
    type Target = pyo3::PyAny;
    type Output = pyo3::Bound<'py, Self::Target>;
    type Error = pyo3::PyErr;

    fn into_pyobject(self, py: pyo3::prelude::Python<'py>) -> Result<Self::Output, Self::Error> {
        match self {
            Self::DuckDB(..) => pyo3::Bound::new(
                py,
                pyo3::PyClassInitializer::from(PyDialect(self)).add_subclass(PyDuckDB),
            )
            .map(pyo3::Bound::into_any),
            Self::MsSQL(..) => pyo3::Bound::new(
                py,
                pyo3::PyClassInitializer::from(PyDialect(self)).add_subclass(PyMsSQL),
            )
            .map(pyo3::Bound::into_any),
            Self::MySQL(..) => pyo3::Bound::new(
                py,
                pyo3::PyClassInitializer::from(PyDialect(self)).add_subclass(PyMySQL),
            )
            .map(pyo3::Bound::into_any),
            Self::Oracle(..) => pyo3::Bound::new(
                py,
                pyo3::PyClassInitializer::from(PyDialect(self)).add_subclass(PyOracle),
            )
            .map(pyo3::Bound::into_any),
            Self::PostgreSQL(..) => pyo3::Bound::new(
                py,
                pyo3::PyClassInitializer::from(PyDialect(self)).add_subclass(PyPostgreSQL),
            )
            .map(pyo3::Bound::into_any),
            Self::SQLite(..) => pyo3::Bound::new(
                py,
                pyo3::PyClassInitializer::from(PyDialect(self)).add_subclass(PySQLite),
            )
            .map(pyo3::Bound::into_any),
        }
    }
}

#[pyo3::pymodule(name = "dialect", gil_used = false)]
pub mod dialect_mod {
    #[pymodule_export]
    use super::PyDialect;
    #[pymodule_export]
    use super::PyDuckDB;
    #[pymodule_export]
    use super::PyMsSQL;
    #[pymodule_export]
    use super::PyMySQL;
    #[pymodule_export]
    use super::PyOracle;
    #[pymodule_export]
    use super::PyPostgreSQL;
    #[pymodule_export]
    use super::PySQLite;
}
