use crate::dialects;

rapidquery_macros::pyclass_dispatch! {
    #[derive(Debug, Clone, Copy)]
    "rapidquery.dialects.Dialect" PyDialect(dialects::Dialect),

    #[derive(Debug, Clone, Copy)]
    new "rapidquery.dialects.DuckDB" PyDuckDB => dialects::Dialect::DuckDB(dialects::DuckDB),
    #[derive(Debug, Clone, Copy)]
    new "rapidquery.dialects.MsSQL" PyMsSQL => dialects::Dialect::MsSQL(dialects::MsSQL),
    #[derive(Debug, Clone, Copy)]
    new "rapidquery.dialects.MySQL" PyMySQL => dialects::Dialect::MySQL(dialects::MySQL),
    #[derive(Debug, Clone, Copy)]
    new "rapidquery.dialects.Oracle" PyOracle => dialects::Dialect::Oracle(dialects::Oracle),
    #[derive(Debug, Clone, Copy)]
    new "rapidquery.dialects.PostgreSQL" PyPostgreSQL => dialects::Dialect::PostgreSQL(dialects::PostgreSQL),
    #[derive(Debug, Clone, Copy)]
    new "rapidquery.dialects.SQLite" PySQLite => dialects::Dialect::SQLite(dialects::SQLite),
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

impl<'py> pyo3::IntoPyObject<'py> for dialects::Dialect {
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
