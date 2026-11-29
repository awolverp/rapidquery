use crate::dialect;

rapidquery_macros::pyclass_dispatch! {
    #[derive(Debug, Clone, Copy)]
    "rapidquery.dialect.Dialect" PyDialect(dialect::Dialect),

    #[derive(Debug, Clone, Copy)]
    new "rapidquery.dialect.DuckDB" PyDuckDB => dialect::Dialect::DuckDB(dialect::DuckDB),
    #[derive(Debug, Clone, Copy)]
    new "rapidquery.dialect.MsSQL" PyMsSQL => dialect::Dialect::MsSQL(dialect::MsSQL),
    #[derive(Debug, Clone, Copy)]
    new "rapidquery.dialect.MySQL" PyMySQL => dialect::Dialect::MySQL(dialect::MySQL),
    #[derive(Debug, Clone, Copy)]
    new "rapidquery.dialect.Oracle" PyOracle => dialect::Dialect::Oracle(dialect::Oracle),
    #[derive(Debug, Clone, Copy)]
    new "rapidquery.dialect.PostgreSQL" PyPostgreSQL => dialect::Dialect::PostgreSQL(dialect::PostgreSQL),
    #[derive(Debug, Clone, Copy)]
    new "rapidquery.dialect.SQLite" PySQLite => dialect::Dialect::SQLite(dialect::SQLite),
}

macro_rules! map_into_pyobject {
    (
        $self:expr,
        $py:expr,
        $($name:ident => $type:path,)+
    ) => {
        match $self {
            $(
                Self::$name(..) => pyo3::Bound::new(
                    $py,
                    pyo3::PyClassInitializer::from(PyDialect($self)).add_subclass($type),
                ).map(pyo3::Bound::into_any),
            )+
        }
    };
}

impl<'py> pyo3::IntoPyObject<'py> for dialect::Dialect {
    type Target = pyo3::PyAny;
    type Output = pyo3::Bound<'py, Self::Target>;
    type Error = pyo3::PyErr;

    fn into_pyobject(self, py: pyo3::prelude::Python<'py>) -> Result<Self::Output, Self::Error> {
        map_into_pyobject!(
            self,
            py,
            DuckDB => PyDuckDB,
            MsSQL => PyMsSQL,
            MySQL => PyMySQL,
            Oracle => PyOracle,
            PostgreSQL => PyPostgreSQL,
            SQLite => PySQLite,
        )
    }
}
