use rapidquery_internal::pyutils;

use crate::ast::ddl;
use crate::ast::expr;
use crate::error;
use crate::python::from_pyobject;

/// Base of every DDL statement. Construct a subclass, not this class.
#[rapidquery_macros::pyclass("rapidquery.ddl.DataDefinitionLanguage", subclass)]
#[derive(Debug, Clone, Copy)]
pub struct PyDataDefinitionLanguage;

/// Represents a `CREATE SCHEMA` statement. Wraps [`CreateSchema`](struct@crate::ast::ddl::CreateSchema).
#[rapidquery_macros::pyclass("rapidquery.ddl.CreateSchema", extends=PyDataDefinitionLanguage, eq, hash)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PyCreateSchema(pub(super) ddl::CreateSchema);

/// Represents a `DROP SCHEMA` statement. Wraps [`DropSchema`](struct@crate::ast::ddl::DropSchema).
#[rapidquery_macros::pyclass("rapidquery.ddl.DropSchema", extends=PyDataDefinitionLanguage, eq, hash)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PyDropSchema(pub(super) ddl::DropSchema);

/// One key of a `CREATE INDEX` column list. Wraps [`IndexColumn`](struct@crate::ast::ddl::IndexColumn).
#[rapidquery_macros::pyclass("rapidquery.ddl.IndexColumn")]
#[derive(Debug, Clone)]
pub struct PyIndexColumn(pub(super) ddl::IndexColumn);

/// Represents a `CREATE INDEX` statement. Wraps [`CreateIndex`](struct@crate::ast::ddl::CreateIndex).
#[rapidquery_macros::pyclass("rapidquery.ddl.CreateIndex", extends=PyDataDefinitionLanguage)]
#[derive(Debug, Clone)]
pub struct PyCreateIndex(pub(super) ddl::CreateIndex);

/// Represents a `DROP INDEX` statement. Wraps [`DropIndex`](struct@crate::ast::ddl::DropIndex).
#[rapidquery_macros::pyclass("rapidquery.ddl.DropIndex", extends=PyDataDefinitionLanguage, eq, hash)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PyDropIndex(pub(super) ddl::DropIndex);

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
        behavior: Option<from_pyobject::IntoFromStr<ddl::DropBehavior>>,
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

#[pyo3::pymethods]
impl PyIndexColumn {
    #[new]
    #[pyo3(signature=(column, *, order=None))]
    fn new(
        column: from_pyobject::IntoExpr<true>,
        order: Option<from_pyobject::IntoFromStr<ddl::Order>>,
    ) -> Self {
        Self(ddl::IndexColumn { column: column.0, order: order.map_or(ddl::Order::Asc, |x| x.0) })
    }

    #[getter]
    fn column(&self) -> expr::Expr {
        self.0.column.clone()
    }

    #[getter]
    fn order(&self) -> &'static str {
        self.0.order.into()
    }

    fn __richcmp__(
        slf: pyo3::PyRef<'_, Self>,
        other: pyo3::Bound<'_, pyo3::PyAny>,
        op: pyo3::basic::CompareOp,
    ) -> pyo3::PyResult<pyo3::Py<pyo3::PyAny>> {
        use pyo3::IntoPyObjectExt;

        match op {
            pyo3::basic::CompareOp::Eq => {
                if let Ok(other) = other.cast::<Self>() {
                    slf.0.python_eq(slf.py(), &other.get().0)?.into_py_any(slf.py())
                } else {
                    Ok(slf.py().NotImplemented())
                }
            }
            pyo3::basic::CompareOp::Ne => {
                if let Ok(other) = other.cast::<Self>() {
                    (!slf.0.python_eq(slf.py(), &other.get().0)?).into_py_any(slf.py())
                } else {
                    Ok(slf.py().NotImplemented())
                }
            }
            _ => Ok(slf.py().NotImplemented()),
        }
    }

    fn __repr__(slf: pyo3::PyRef<'_, Self>) -> pyo3::PyResult<String> {
        use crate::traits::PythonRepr;

        let fmt = slf.0.python_repr(slf.py())?;
        Ok(fmt.into_string())
    }
}

#[pyo3::pymethods]
impl PyCreateIndex {
    #[new]
    #[allow(clippy::too_many_arguments)]
    #[pyo3(signature=(
        name,
        table_name,
        columns,
        *,
        unique=false,
        if_not_exists=false,
        include=None,
        predicate=None,
        index_type=None
    ))]
    fn new(
        name: &str,
        table_name: from_pyobject::IntoIdent,
        columns: Vec<from_pyobject::IntoIndexColumn>,
        unique: bool,
        if_not_exists: bool,
        include: Option<Vec<String>>,
        predicate: Option<from_pyobject::IntoExpr>,
        index_type: Option<&str>,
    ) -> error::Result<pyo3::PyClassInitializer<Self>> {
        if name.is_empty() {
            return Err(error::Error::value_error("index name cannot be empty"));
        }
        if columns.is_empty() {
            return Err(error::Error::value_error("index columns list cannot be empty"));
        }

        let include = include.unwrap_or_default();
        if include.iter().any(String::is_empty) {
            return Err(error::Error::value_error("INCLUDE column name cannot be empty"));
        }

        let index_type = match index_type {
            None => None,
            Some("") => return Err(error::Error::value_error("index_type cannot be empty")),
            Some(text) => Some(arcstr::ArcStr::from(text)),
        };

        let result = ddl::CreateIndex {
            name: arcstr::ArcStr::from(name),
            unique,
            if_not_exists,
            table_name: table_name.0,
            columns: columns.into_iter().map(|x| x.0).collect(),
            predicate: predicate.map(|x| x.0),
            include: include.into_iter().map(arcstr::ArcStr::from).collect(),
            index_type,
        };

        Ok(pyo3::PyClassInitializer::from(PyDataDefinitionLanguage).add_subclass(Self(result)))
    }

    #[getter]
    fn name(&self) -> String {
        self.0.name.to_string()
    }

    #[getter]
    fn unique(&self) -> bool {
        self.0.unique
    }

    #[getter]
    fn if_not_exists(&self) -> bool {
        self.0.if_not_exists
    }

    #[getter]
    fn table_name(&self) -> expr::Expr {
        expr::Expr::new(self.0.table_name.clone())
    }

    #[getter]
    fn columns<'py>(&self, py: pyo3::Python<'py>) -> pyo3::PyResult<pyo3::Bound<'py, pyo3::PyAny>> {
        use pyo3::IntoPyObject;

        unsafe {
            pyutils::iterator_to_tuple(
                py,
                self.0.columns.len() as isize,
                self.0
                    .columns
                    .iter()
                    .map(|x| PyIndexColumn(x.clone()).into_pyobject(py).map(|b| b.into_ptr())),
            )
        }
    }

    #[getter]
    fn predicate(&self) -> Option<expr::Expr> {
        self.0.predicate.clone()
    }

    #[getter]
    fn include(&self) -> Vec<String> {
        self.0.include.iter().map(ToString::to_string).collect()
    }

    #[getter]
    fn index_type(&self) -> Option<String> {
        self.0.index_type.as_ref().map(ToString::to_string)
    }

    /// Render this statement as raw SQL (values inlined as literals).
    fn to_sql(
        &self,
        dialect: pyo3::Bound<'_, super::dialects::PyDialect>,
    ) -> error::Result<String> {
        use crate::traits::write_sql::Buffered;

        Buffered::from_write_sql(dialect.py(), 128, &self.0, dialect.get().as_ref())
            .map(Buffered::into_string)
    }

    fn __richcmp__(
        slf: pyo3::PyRef<'_, Self>,
        other: pyo3::Bound<'_, pyo3::PyAny>,
        op: pyo3::basic::CompareOp,
    ) -> pyo3::PyResult<pyo3::Py<pyo3::PyAny>> {
        use pyo3::IntoPyObjectExt;

        match op {
            pyo3::basic::CompareOp::Eq => {
                if let Ok(other) = other.cast::<Self>() {
                    slf.0.python_eq(slf.py(), &other.get().0)?.into_py_any(slf.py())
                } else {
                    Ok(slf.py().NotImplemented())
                }
            }
            pyo3::basic::CompareOp::Ne => {
                if let Ok(other) = other.cast::<Self>() {
                    (!slf.0.python_eq(slf.py(), &other.get().0)?).into_py_any(slf.py())
                } else {
                    Ok(slf.py().NotImplemented())
                }
            }
            _ => Ok(slf.py().NotImplemented()),
        }
    }

    fn __repr__(slf: pyo3::PyRef<'_, Self>) -> pyo3::PyResult<String> {
        use crate::traits::PythonRepr;

        let fmt = slf.0.python_repr(slf.py())?;
        Ok(fmt.into_string())
    }
}

#[pyo3::pymethods]
impl PyDropIndex {
    #[new]
    #[pyo3(signature=(name, *, table_name=None, if_exists=false, behavior=None))]
    fn new(
        name: &str,
        table_name: Option<from_pyobject::IntoIdent>,
        if_exists: bool,
        behavior: Option<from_pyobject::IntoFromStr<ddl::DropBehavior>>,
    ) -> error::Result<pyo3::PyClassInitializer<Self>> {
        if name.is_empty() {
            return Err(error::Error::value_error("index name cannot be empty"));
        }

        let result = ddl::DropIndex {
            name: arcstr::ArcStr::from(name),
            table_name: table_name.map(|x| x.0),
            if_exists,
            behavior: behavior.map(|x| x.0),
        };

        Ok(pyo3::PyClassInitializer::from(PyDataDefinitionLanguage).add_subclass(Self(result)))
    }

    #[getter]
    fn name(&self) -> String {
        self.0.name.to_string()
    }

    #[getter]
    fn table_name(&self) -> Option<expr::Expr> {
        self.0.table_name.as_ref().cloned().map(expr::Expr::new)
    }

    #[getter]
    fn if_exists(&self) -> bool {
        self.0.if_exists
    }

    #[getter]
    fn behavior(&self) -> Option<&'static str> {
        self.0.behavior.map(Into::into)
    }

    /// Render this statement as raw SQL (values inlined as literals).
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
