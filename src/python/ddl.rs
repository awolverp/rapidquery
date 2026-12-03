use crate::ast::ddl;
use crate::error;
use crate::python::from_pyobject;

/// Base of every DDL statement. Construct a subclass, not this class.
#[rapidquery_macros::pyclass("rapidquery.ddl.DataDefinitionLanguage", subclass)]
#[derive(Debug, Clone, Copy)]
pub struct PyDataDefinitionLanguage;

/// Represents a `CREATE SCHEMA` statement. Wraps [`CreateSchema`](struct@crate::ast::ddl::CreateSchema).
#[rapidquery_macros::pyclass("rapidquery.ddl.CreateSchema", extends=PyDataDefinitionLanguage, eq, hash)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PyCreateSchema(ddl::CreateSchema);

/// Represents a `DROP SCHEMA` statement. Wraps [`DropSchema`](struct@crate::ast::ddl::DropSchema).
#[rapidquery_macros::pyclass("rapidquery.ddl.DropSchema", extends=PyDataDefinitionLanguage, eq, hash)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PyDropSchema(ddl::DropSchema);

#[pyo3::pymethods]
impl PyCreateSchema {
    #[new]
    #[pyo3(signature=(name, *, if_not_exists=false, authorization=None))]
    fn new(
        name: &str,
        if_not_exists: bool,
        authorization: Option<&str>,
    ) -> pyo3::PyClassInitializer<Self> {
        let result = ddl::CreateSchema {
            name: name.into(),
            if_not_exists,
            authorization: authorization.map(Into::into),
        };

        pyo3::PyClassInitializer::from(PyDataDefinitionLanguage).add_subclass(Self(result))
    }

    #[getter]
    fn name(&self) -> String {
        self.0.name.to_string()
    }

    #[getter]
    fn if_not_exists(&self) -> bool {
        self.0.if_not_exists
    }

    #[getter]
    fn authorization(&self) -> Option<String> {
        self.0.authorization.as_ref().map(|x| x.to_string())
    }

    /// Render this expression as raw SQL (values inlined as literals).
    fn to_sql(
        &self,
        dialect: pyo3::Bound<'_, super::dialects::PyDialect>,
    ) -> error::Result<String> {
        use crate::traits::write_sql::Buffered;

        Buffered::from_write_sql(dialect.py(), 128, &self.0, dialect.get().as_ref())
            .map(Buffered::into_string)
    }

    fn __repr__(slf: pyo3::PyRef<'_, Self>) -> pyo3::PyResult<String> {
        use crate::traits::PythonRepr;

        let fmt = slf.0.python_repr(slf.py())?;
        Ok(fmt.into_string())
    }
}

#[pyo3::pymethods]
impl PyDropSchema {
    #[new]
    #[pyo3(signature=(name, *, if_exists=false, behavior=None))]
    fn new(
        name: &str,
        if_exists: bool,
        behavior: Option<from_pyobject::IntoFromStr<ddl::DropSchemaBehavior>>,
    ) -> pyo3::PyClassInitializer<Self> {
        let result =
            ddl::DropSchema { name: name.into(), if_exists, behavior: behavior.map(|x| x.0) };

        pyo3::PyClassInitializer::from(PyDataDefinitionLanguage).add_subclass(Self(result))
    }

    #[getter]
    fn name(&self) -> String {
        self.0.name.to_string()
    }

    #[getter]
    fn if_exists(&self) -> bool {
        self.0.if_exists
    }

    #[getter]
    fn behavior(&self) -> Option<&'static str> {
        self.0.behavior.map(Into::into)
    }

    /// Render this expression as raw SQL (values inlined as literals).
    fn to_sql(
        &self,
        dialect: pyo3::Bound<'_, super::dialects::PyDialect>,
    ) -> error::Result<String> {
        use crate::traits::write_sql::Buffered;

        Buffered::from_write_sql(dialect.py(), 128, &self.0, dialect.get().as_ref())
            .map(Buffered::into_string)
    }

    fn __repr__(slf: pyo3::PyRef<'_, Self>) -> pyo3::PyResult<String> {
        use crate::traits::PythonRepr;

        let fmt = slf.0.python_repr(slf.py())?;
        Ok(fmt.into_string())
    }
}
