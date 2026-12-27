//! PyO3 wrappers for SQL dialects (`rapidquery._core.dialects`).

use std::hash::Hasher;

use crate::dialects;
use crate::error;
use crate::python::from_pyobject;

rapidquery_macros::pyclass_dispatch! {
    #[module = "rapidquery.dialects"]
    #[derive(Debug, Clone, Copy)]
    pub struct PyDialect(dialects::Dialect) {
        new PyDuckDB => DuckDB(dialects::DuckDB),
        new PyMsSQL => MsSQL(dialects::MsSQL),
        new PyMySQL => MySQL(dialects::MySQL),
        new PyOracle => Oracle(dialects::Oracle),
        new PyPostgreSQL => PostgreSQL(dialects::PostgreSQL),
        new PySQLite => SQLite(dialects::SQLite),
    }
}

#[pyo3::pymethods]
impl PyDialect {
    #[inline(never)]
    fn name(&self) -> &'static str {
        use crate::dialects::DialectExt;

        self.0.name()
    }

    #[inline(never)]
    fn translate_data_type(
        &self,
        py: pyo3::Python,
        data_type: from_pyobject::IntoDataType,
    ) -> error::Result<String> {
        use crate::traits::write_sql::Buffered;

        Buffered::from_write_sql(py, 128, &data_type.0, &self.0).map(Buffered::into_string)
    }

    // TODO: add some useful methods

    fn __hash__(&self) -> u64 {
        use std::hash::DefaultHasher;
        use std::hash::Hash;

        let mut state = DefaultHasher::new();
        self.0.hash(&mut state);
        state.finish()
    }

    fn __eq__(&self, other: pyo3::Bound<'_, Self>) -> bool {
        self.0 == other.get().0
    }
}
