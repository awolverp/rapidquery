//! PyO3 wrappers for DDL statements, columns, and table constraints.

use rapidquery_internal::pyutils;

use crate::ast::ddl;
use crate::ast::expr;
use crate::error;
use crate::python::from_pyobject;

/// Base of every DDL statement. Construct a subclass, not this class.
#[rapidquery_macros::pyclass("rapidquery.ddl.DataDefinitionLanguage", subclass)]
#[derive(Debug, Clone, Copy, Default)]
pub struct PyDataDefinitionLanguage;

/// Represents a `CREATE SCHEMA` statement. Wraps [`CreateSchema`](struct@crate::ast::ddl::CreateSchema).
#[rapidquery_macros::pyclass("rapidquery.ddl.CreateSchema", extends=PyDataDefinitionLanguage, eq, hash)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PyCreateSchema(pub(super) ddl::CreateSchema);

/// Represents a `DROP SCHEMA` statement. Wraps [`DropSchema`](struct@crate::ast::ddl::DropSchema).
#[rapidquery_macros::pyclass("rapidquery.ddl.DropSchema", extends=PyDataDefinitionLanguage, eq, hash)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PyDropSchema(pub(super) ddl::DropSchema);

/// Represents a `DROP TABLE` statement. Wraps [`DropTable`](struct@crate::ast::ddl::DropTable).
#[rapidquery_macros::pyclass("rapidquery.ddl.DropTable", extends=PyDataDefinitionLanguage, eq, hash)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PyDropTable(pub(super) ddl::DropTable);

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

rapidquery_macros::pyclass_dispatch! {
    #[module = "rapidquery.ddl"]
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    #[pyo3(extends = PyDataDefinitionLanguage, eq, hash)]
    pub struct PyAlterIndex(ddl::AlterIndex) {
        PyAlterIndexRename => Rename(ddl::AlterIndexRename),
        PyAlterIndexRebuild => Rebuild(ddl::AlterIndexRebuild),
    }
}

/// Column definition. Wraps [`Column`](struct@crate::ast::ddl::Column).
#[rapidquery_macros::pyclass("rapidquery.ddl.Column")]
#[derive(Debug, Clone)]
pub struct PyColumn(pub(super) ddl::Column);

rapidquery_macros::pyclass_dispatch! {
    #[module = "rapidquery.ddl"]
    #[derive(Debug)]
    pub struct PyConstraint(ddl::Constraint) {
        PyUniqueConstraint => Unique(ddl::UniqueConstraint),
        PyPrimaryKeyConstraint => PrimaryKey(ddl::PrimaryKeyConstraint),
        PyForeignKeyConstraint => ForeignKey(ddl::ForeignKeyConstraint),
        PyCheckConstraint => Check(ddl::CheckConstraint),
    }
}

/// Represents a `CREATE TABLE` statement. Wraps [`CreateTable`](struct@crate::ast::ddl::CreateTable).
#[rapidquery_macros::pyclass("rapidquery.ddl.CreateTable", extends=PyDataDefinitionLanguage)]
#[derive(Debug, Clone)]
pub struct PyCreateTable(pub(super) ddl::CreateTable);

rapidquery_macros::pyclass_dispatch! {
    #[module = "rapidquery.ddl"]
    #[derive(Debug)]
    #[pyo3(extends = PyDataDefinitionLanguage)]
    pub struct PyAlterTable(ddl::AlterTable) {
        PyAlterTableAddColumn => AddColumn(ddl::AlterTableAddColumn),
        PyAlterTableDropColumn => DropColumn(ddl::AlterTableDropColumn),
        PyAlterTableRenameTable => RenameTable(ddl::AlterTableRenameTable),
        PyAlterTableRenameColumn => RenameColumn(ddl::AlterTableRenameColumn),
        PyAlterTableAddConstraint => AddConstraint(ddl::AlterTableAddConstraint),
        PyAlterTableDropConstraint => DropConstraint(ddl::AlterTableDropConstraint),
    }
}

/// Represents a `CREATE TYPE` statement. Wraps [`CreateType`](struct@crate::ast::ddl::CreateType).
#[rapidquery_macros::pyclass("rapidquery.ddl.CreateType", extends=PyDataDefinitionLanguage, eq, hash)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PyCreateType(pub(super) ddl::CreateType);

/// Represents a `DROP TYPE` statement. Wraps [`DropType`](struct@crate::ast::ddl::DropType).
#[rapidquery_macros::pyclass("rapidquery.ddl.DropType", extends=PyDataDefinitionLanguage, eq, hash)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PyDropType(pub(super) ddl::DropType);

rapidquery_macros::pyclass_dispatch! {
    #[module = "rapidquery.ddl"]
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    #[pyo3(extends = PyDataDefinitionLanguage, eq, hash)]
    pub struct PyAlterType(ddl::AlterType) {
        PyAlterTypeRename => Rename(ddl::AlterTypeRename),
        PyAlterTypeAddValue => AddValue(ddl::AlterTypeAddValue),
        PyAlterTypeRenameValue => RenameValue(ddl::AlterTypeRenameValue),
    }
}

/// Represents a `CREATE SEQUENCE` statement. Wraps [`CreateSequence`](struct@crate::ast::ddl::CreateSequence).
#[rapidquery_macros::pyclass("rapidquery.ddl.CreateSequence", extends=PyDataDefinitionLanguage, eq, hash)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PyCreateSequence(pub(super) ddl::CreateSequence);

/// Represents a `DROP SEQUENCE` statement. Wraps [`DropSequence`](struct@crate::ast::ddl::DropSequence).
#[rapidquery_macros::pyclass("rapidquery.ddl.DropSequence", extends=PyDataDefinitionLanguage, eq, hash)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PyDropSequence(pub(super) ddl::DropSequence);

/// Represents an `ALTER SEQUENCE` statement. Wraps [`AlterSequence`](struct@crate::ast::ddl::AlterSequence).
#[rapidquery_macros::pyclass("rapidquery.ddl.AlterSequence", extends=PyDataDefinitionLanguage, eq, hash)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PyAlterSequence(pub(super) ddl::AlterSequence);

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
impl PyDropTable {
    #[new]
    #[pyo3(signature=(name, *, if_exists=false, behavior=None))]
    fn new(
        name: from_pyobject::IntoIdent,
        if_exists: bool,
        behavior: Option<from_pyobject::IntoFromStr<ddl::DropBehavior>>,
    ) -> error::Result<pyo3::PyClassInitializer<Self>> {
        let result = ddl::DropTable { name: name.0, if_exists, behavior: behavior.map(|x| x.0) };

        Ok(pyo3::PyClassInitializer::from(PyDataDefinitionLanguage).add_subclass(Self(result)))
    }

    #[getter]
    fn name(&self) -> expr::Expr {
        expr::Expr::new(self.0.name.clone())
    }

    #[getter]
    fn if_exists(&self) -> bool {
        self.0.if_exists
    }

    #[getter]
    fn behavior(&self) -> Option<&'static str> {
        self.0.behavior.map(Into::into)
    }

    /// Render this statement as raw SQL.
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

#[inline(always)]
fn validate_index_name(name: &str, message: &str) -> error::Result<arcstr::ArcStr> {
    if name.is_empty() {
        return Err(error::Error::value_error(message));
    }
    Ok(arcstr::ArcStr::from(name))
}

#[pyo3::pymethods]
impl PyDropIndex {
    #[new]
    #[pyo3(signature=(name, table_name, *, if_exists=false, behavior=None))]
    fn new(
        name: &str,
        table_name: from_pyobject::IntoIdent,
        if_exists: bool,
        behavior: Option<from_pyobject::IntoFromStr<ddl::DropBehavior>>,
    ) -> error::Result<pyo3::PyClassInitializer<Self>> {
        let result = ddl::DropIndex {
            name: validate_index_name(name, "index name cannot be empty")?,
            table_name: table_name.0,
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
    fn table_name(&self) -> expr::Expr {
        expr::Expr::new(self.0.table_name.clone())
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

#[pyo3::pymethods]
impl PyAlterIndex {
    #[getter]
    fn name(&self) -> String {
        self.0.name().to_string()
    }

    #[getter]
    fn table_name(&self) -> expr::Expr {
        expr::Expr::new(self.0.table_name().clone())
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

#[pyo3::pymethods]
impl PyAlterType {
    #[getter]
    fn name(&self) -> expr::Expr {
        expr::Expr::new(self.0.name().clone())
    }

    /// Render this statement as raw SQL.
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
impl PyAlterTypeRename {
    #[new]
    fn new(
        name: from_pyobject::IntoIdent,
        to_name: &str,
    ) -> error::Result<pyo3::PyClassInitializer<Self>> {
        if to_name.is_empty() {
            return Err(error::Error::value_error("new type name cannot be empty"));
        }

        Ok(Self::init(ddl::AlterTypeRename {
            name: name.0,
            to_name: arcstr::ArcStr::from(to_name),
        }))
    }

    #[getter]
    fn to_name(slf: pyo3::PyRef<'_, Self>) -> String {
        Self::to_inner(&slf).to_name.to_string()
    }
}

#[pyo3::pymethods]
impl PyAlterTypeAddValue {
    #[new]
    #[pyo3(signature=(name, value, *, position=None))]
    fn new(
        name: from_pyobject::IntoIdent,
        value: &str,
        position: Option<(String, String)>,
    ) -> error::Result<pyo3::PyClassInitializer<Self>> {
        if value.is_empty() {
            return Err(error::Error::value_error("enum value cannot be empty"));
        }

        let position = match position {
            Some((direction, reference)) => {
                if reference.is_empty() {
                    return Err(error::Error::value_error(
                        "position reference value cannot be empty",
                    ));
                }

                match direction.as_str() {
                    "BEFORE" => {
                        Some(ddl::AlterTypeValuePosition::Before(arcstr::ArcStr::from(reference)))
                    }
                    "AFTER" => {
                        Some(ddl::AlterTypeValuePosition::After(arcstr::ArcStr::from(reference)))
                    }
                    _ => {
                        return Err(error::Error::value_error(
                            "position must be 'BEFORE' or 'AFTER'",
                        ));
                    }
                }
            }
            None => None,
        };

        Ok(Self::init(ddl::AlterTypeAddValue {
            name: name.0,
            value: arcstr::ArcStr::from(value),
            position,
        }))
    }

    #[getter]
    fn position(slf: pyo3::PyRef<'_, Self>) -> Option<(&'static str, String)> {
        Self::to_inner(&slf).position.as_ref().map(|position| match position {
            ddl::AlterTypeValuePosition::Before(value) => ("BEFORE", value.to_string()),
            ddl::AlterTypeValuePosition::After(value) => ("AFTER", value.to_string()),
        })
    }

    #[getter]
    fn value(slf: pyo3::PyRef<'_, Self>) -> String {
        Self::to_inner(&slf).value.to_string()
    }
}

#[pyo3::pymethods]
impl PyAlterTypeRenameValue {
    #[new]
    fn new(
        name: from_pyobject::IntoIdent,
        old_value: &str,
        new_value: &str,
    ) -> error::Result<pyo3::PyClassInitializer<Self>> {
        if old_value.is_empty() || new_value.is_empty() {
            return Err(error::Error::value_error("enum values cannot be empty"));
        }

        Ok(Self::init(ddl::AlterTypeRenameValue {
            name: name.0,
            old_value: arcstr::ArcStr::from(old_value),
            new_value: arcstr::ArcStr::from(new_value),
        }))
    }

    #[getter]
    fn old_value(slf: pyo3::PyRef<'_, Self>) -> String {
        Self::to_inner(&slf).old_value.to_string()
    }

    #[getter]
    fn new_value(slf: pyo3::PyRef<'_, Self>) -> String {
        Self::to_inner(&slf).new_value.to_string()
    }
}

#[pyo3::pymethods]
impl PyAlterIndexRename {
    #[new]
    fn new(
        name: &str,
        table_name: from_pyobject::IntoIdent,
        to_name: &str,
    ) -> error::Result<pyo3::PyClassInitializer<Self>> {
        Ok(Self::init(ddl::AlterIndexRename {
            name: validate_index_name(name, "index name cannot be empty")?,
            table_name: table_name.0,
            to_name: validate_index_name(to_name, "new index name cannot be empty")?,
        }))
    }

    #[getter]
    fn to_name(slf: pyo3::PyRef<'_, Self>) -> String {
        Self::to_inner(&slf).to_name.to_string()
    }
}

#[pyo3::pymethods]
impl PyAlterIndexRebuild {
    #[new]
    #[pyo3(signature=(name, table_name, *, online=false))]
    fn new(
        name: &str,
        table_name: from_pyobject::IntoIdent,
        online: bool,
    ) -> error::Result<pyo3::PyClassInitializer<Self>> {
        Ok(Self::init(ddl::AlterIndexRebuild {
            name: validate_index_name(name, "index name cannot be empty")?,
            table_name: table_name.0,
            online,
        }))
    }

    #[getter]
    fn online(slf: pyo3::PyRef<'_, Self>) -> bool {
        Self::to_inner(&slf).online
    }
}

#[pyo3::pymethods]
impl PyColumn {
    #[new]
    #[allow(clippy::too_many_arguments)]
    #[pyo3(signature=(
        name,
        data_type,
        /,
        primary_key=false,
        unique=false,
        nullable=None,
        default=pyutils::Maybe::Undefined,
        check=pyutils::Maybe::Undefined,
        comment=None,
        auto_increment=false,
        generated=pyutils::Maybe::Undefined,
        generated_type=None,
        *,
        extra=None,
    ))]
    fn new(
        name: &str,
        data_type: from_pyobject::IntoDataType,
        primary_key: bool,
        unique: bool,
        nullable: Option<bool>,
        default: pyutils::Maybe<from_pyobject::IntoExpr>,
        check: pyutils::Maybe<from_pyobject::IntoExpr>,
        comment: Option<&str>,
        auto_increment: bool,
        generated: pyutils::Maybe<from_pyobject::IntoExpr>,
        generated_type: Option<from_pyobject::IntoFromStr<ddl::ColumnGeneratedType>>,
        extra: Option<&str>,
    ) -> error::Result<Self> {
        if name.is_empty() {
            return Err(error::Error::value_error("column name cannot be empty"));
        }

        let nullable = nullable.unwrap_or(!primary_key && !auto_increment);

        Ok(Self(ddl::Column {
            name: arcstr::ArcStr::from(name),
            data_type: data_type.0,
            primary_key,
            // primary_key columns are unique by default, so `UNIQUE` is redundant.
            unique: !primary_key && unique,
            nullable,
            default: default.ok().map(|x| x.0),
            check: check.ok().map(|x| x.0),
            extra: extra.map(arcstr::ArcStr::from),
            comment: comment.map(arcstr::ArcStr::from),
            auto_increment,
            generated: generated.ok().map(|x| ddl::ColumnGenerated {
                expression: x.0,
                generated_type: generated_type.map(|t| t.0),
            }),
        }))
    }

    #[getter]
    fn name(&self) -> &str {
        &self.0.name
    }

    #[getter]
    fn data_type(&self) -> &str {
        self.0.data_type.as_str()
    }

    #[getter]
    fn primary_key(&self) -> bool {
        self.0.primary_key
    }

    #[getter]
    fn unique(&self) -> bool {
        self.0.unique
    }

    #[getter]
    fn nullable(&self) -> bool {
        self.0.nullable
    }

    #[getter]
    fn default(&self) -> Option<expr::Expr> {
        self.0.default.clone()
    }

    #[getter]
    fn check(&self) -> Option<expr::Expr> {
        self.0.check.clone()
    }

    #[getter]
    fn extra(&self) -> Option<&str> {
        self.0.extra.as_deref()
    }

    #[getter]
    fn comment(&self) -> Option<&str> {
        self.0.comment.as_deref()
    }

    #[getter]
    fn auto_increment(&self) -> bool {
        self.0.auto_increment
    }

    #[getter]
    fn generated(&self) -> Option<expr::Expr> {
        self.0.generated.as_ref().map(|x| x.expression.clone())
    }

    #[getter]
    fn generated_type(&self) -> Option<&'static str> {
        self.0.generated.as_ref().and_then(|x| x.generated_type.map(Into::into))
    }

    #[getter]
    fn __expr__(&self) -> error::Result<expr::Expr> {
        Ok(expr::Expr::new(expr::Ident::from(expr::IdentPart::quoted(self.0.name.as_str())?)))
    }

    #[getter]
    #[inline(always)]
    fn __ident__(&self) -> error::Result<expr::Expr> {
        self.__expr__()
    }

    #[inline(always)]
    fn to_expr(&self) -> error::Result<expr::Expr> {
        self.__expr__()
    }

    /// Render this column definition as raw SQL.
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

fn collect_constraint_columns(columns: pyutils::ArgsType) -> error::Result<Vec<arcstr::ArcStr>> {
    use pyo3::types::PyAnyMethods;
    use pyo3::types::PyTupleMethods;

    if columns.is_empty() {
        return Err(error::Error::value_error("at least one column is required"));
    }

    let mut converted = Vec::with_capacity(columns.len());
    for c in columns.iter() {
        let s = c.extract::<&str>()?;
        if s.is_empty() {
            return Err(error::Error::value_error("column name cannot be empty"));
        }
        converted.push(arcstr::ArcStr::from(s));
    }

    Ok(converted)
}

fn normalize_constraint_name(name: Option<&str>) -> error::Result<Option<arcstr::ArcStr>> {
    match name {
        None => Ok(None),
        Some("") => Err(error::Error::value_error("constraint name cannot be empty")),
        Some(n) => Ok(Some(arcstr::ArcStr::from(n))),
    }
}

#[pyo3::pymethods]
impl PyConstraint {
    #[getter]
    fn name(&self) -> Option<&str> {
        self.0.name()
    }

    /// Render this constraint as raw SQL.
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
impl PyUniqueConstraint {
    #[new]
    #[pyo3(signature=(*columns, name=None))]
    fn new(
        columns: pyutils::ArgsType,
        name: Option<&str>,
    ) -> error::Result<pyo3::PyClassInitializer<Self>> {
        let inner = ddl::UniqueConstraint {
            name: normalize_constraint_name(name)?,
            columns: collect_constraint_columns(columns)?,
        };

        Ok(Self::init(inner))
    }

    #[getter]
    fn columns<'py>(slf: pyo3::PyRef<'py, Self>) -> pyo3::PyResult<pyo3::Bound<'py, pyo3::PyAny>> {
        let inner = Self::to_inner(&slf);
        unsafe {
            pyutils::iterator_to_tuple(
                slf.py(),
                inner.columns.len() as isize,
                inner
                    .columns
                    .iter()
                    .map(|col| Ok(pyo3::types::PyString::new(slf.py(), col.as_str()).into_ptr())),
            )
        }
    }
}

#[pyo3::pymethods]
impl PyPrimaryKeyConstraint {
    #[new]
    #[pyo3(signature=(*columns, name=None))]
    fn new(
        columns: pyutils::ArgsType,
        name: Option<&str>,
    ) -> error::Result<pyo3::PyClassInitializer<Self>> {
        let inner = ddl::PrimaryKeyConstraint {
            name: normalize_constraint_name(name)?,
            columns: collect_constraint_columns(columns)?,
        };

        Ok(Self::init(inner))
    }

    #[getter]
    fn columns<'py>(slf: pyo3::PyRef<'py, Self>) -> pyo3::PyResult<pyo3::Bound<'py, pyo3::PyAny>> {
        let inner = Self::to_inner(&slf);
        unsafe {
            pyutils::iterator_to_tuple(
                slf.py(),
                inner.columns.len() as isize,
                inner
                    .columns
                    .iter()
                    .map(|col| Ok(pyo3::types::PyString::new(slf.py(), col.as_str()).into_ptr())),
            )
        }
    }
}

#[pyo3::pymethods]
impl PyForeignKeyConstraint {
    #[new]
    #[pyo3(signature=(columns, references, ref_columns, *, name=None, on_delete=None, on_update=None))]
    fn new(
        columns: Vec<String>,
        references: from_pyobject::IntoIdent,
        ref_columns: Vec<String>,
        name: Option<&str>,
        on_delete: Option<from_pyobject::IntoFromStr<ddl::ReferentialAction>>,
        on_update: Option<from_pyobject::IntoFromStr<ddl::ReferentialAction>>,
    ) -> error::Result<pyo3::PyClassInitializer<Self>> {
        if columns.is_empty() || columns.iter().any(String::is_empty) {
            return Err(error::Error::value_error("at least one non-empty column is required"));
        }
        if ref_columns.is_empty() || ref_columns.iter().any(String::is_empty) {
            return Err(error::Error::value_error("at least one non-empty ref_column is required"));
        }

        let inner = ddl::ForeignKeyConstraint {
            name: normalize_constraint_name(name)?,
            columns: columns.into_iter().map(arcstr::ArcStr::from).collect(),
            references: references.0,
            ref_columns: ref_columns.into_iter().map(arcstr::ArcStr::from).collect(),
            on_delete: on_delete.map(|x| x.0),
            on_update: on_update.map(|x| x.0),
        };

        Ok(Self::init(inner))
    }

    #[getter]
    fn columns<'py>(slf: pyo3::PyRef<'py, Self>) -> pyo3::PyResult<pyo3::Bound<'py, pyo3::PyAny>> {
        let inner = Self::to_inner(&slf);
        unsafe {
            pyutils::iterator_to_tuple(
                slf.py(),
                inner.columns.len() as isize,
                inner
                    .columns
                    .iter()
                    .map(|col| Ok(pyo3::types::PyString::new(slf.py(), col.as_str()).into_ptr())),
            )
        }
    }

    #[getter]
    fn references(slf: pyo3::PyRef<'_, Self>) -> expr::Expr {
        expr::Expr::new(Self::to_inner(&slf).references.clone())
    }

    #[getter]
    fn ref_columns<'py>(
        slf: pyo3::PyRef<'py, Self>,
    ) -> pyo3::PyResult<pyo3::Bound<'py, pyo3::PyAny>> {
        let inner = Self::to_inner(&slf);
        unsafe {
            pyutils::iterator_to_tuple(
                slf.py(),
                inner.ref_columns.len() as isize,
                inner
                    .ref_columns
                    .iter()
                    .map(|col| Ok(pyo3::types::PyString::new(slf.py(), col.as_str()).into_ptr())),
            )
        }
    }

    #[getter]
    fn on_delete(slf: pyo3::PyRef<'_, Self>) -> Option<&'static str> {
        Self::to_inner(&slf).on_delete.map(Into::into)
    }

    #[getter]
    fn on_update(slf: pyo3::PyRef<'_, Self>) -> Option<&'static str> {
        Self::to_inner(&slf).on_update.map(Into::into)
    }
}

#[pyo3::pymethods]
impl PyCheckConstraint {
    #[new]
    #[pyo3(signature=(expression, *, name=None))]
    fn new(
        expression: from_pyobject::IntoExpr,
        name: Option<&str>,
    ) -> error::Result<pyo3::PyClassInitializer<Self>> {
        let inner = ddl::CheckConstraint {
            name: normalize_constraint_name(name)?,
            expression: expression.0,
        };

        Ok(Self::init(inner))
    }

    #[getter]
    fn expression(slf: pyo3::PyRef<'_, Self>) -> expr::Expr {
        Self::to_inner(&slf).expression.clone()
    }
}

#[pyo3::pymethods]
impl PyCreateTable {
    #[new]
    #[pyo3(signature=(
        name,
        *args,
        if_not_exists=false,
        temporary=false,
        comment=None,
        extra=None
    ))]
    fn new(
        name: from_pyobject::IntoIdent,
        args: pyutils::ArgsType,
        if_not_exists: bool,
        temporary: bool,
        comment: Option<&str>,
        extra: Option<&str>,
    ) -> error::Result<pyo3::PyClassInitializer<Self>> {
        use pyo3::types::PyTupleMethods;

        let mut columns = Vec::with_capacity(1);
        let mut constraints = Vec::new();

        for arg in args.iter() {
            let ptr = arg.as_ptr();
            unsafe {
                if crate::typeref::check_exact(ptr, crate::typeref::DDL_COLUMN_TYPE) {
                    let col = arg.cast_unchecked::<PyColumn>();
                    columns.push(col.get().0.clone());
                } else if crate::typeref::check(ptr, crate::typeref::DDL_CONSTRAINT_TYPE) {
                    let constraint = arg.cast_unchecked::<PyConstraint>();
                    constraints.push(constraint.get().0.clone());
                } else {
                    let got = pyutils::get_type_name(arg.py(), ptr);
                    return Err(error::Error::type_error(format!(
                        "expected Column or Constraint, got {got}"
                    )));
                }
            }
        }

        if columns.is_empty() {
            return Err(error::Error::value_error("at least one Column is required"));
        }

        let result = ddl::CreateTable {
            name: name.0,
            columns,
            constraints,
            if_not_exists,
            temporary,
            comment: comment.map(arcstr::ArcStr::from),
            extra: extra.map(arcstr::ArcStr::from),
        };

        Ok(pyo3::PyClassInitializer::from(PyDataDefinitionLanguage).add_subclass(Self(result)))
    }

    #[getter]
    fn name(&self) -> expr::Expr {
        expr::Expr::new(self.0.name.clone())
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
                    .map(|col| PyColumn(col.clone()).into_pyobject(py).map(|b| b.into_ptr())),
            )
        }
    }

    #[getter]
    fn constraints<'py>(
        &self,
        py: pyo3::Python<'py>,
    ) -> pyo3::PyResult<pyo3::Bound<'py, pyo3::PyAny>> {
        use pyo3::IntoPyObject;

        unsafe {
            pyutils::iterator_to_tuple(
                py,
                self.0.constraints.len() as isize,
                self.0
                    .constraints
                    .iter()
                    .map(|c| c.clone().into_pyobject(py).map(|b| b.into_ptr())),
            )
        }
    }

    #[getter]
    fn if_not_exists(&self) -> bool {
        self.0.if_not_exists
    }

    #[getter]
    fn temporary(&self) -> bool {
        self.0.temporary
    }

    #[getter]
    fn comment(&self) -> Option<&str> {
        self.0.comment.as_deref()
    }

    #[getter]
    fn extra(&self) -> Option<&str> {
        self.0.extra.as_deref()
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
impl PyAlterTable {
    #[getter]
    fn table_name(&self) -> expr::Expr {
        expr::Expr::new(self.0.table_name().clone())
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
impl PyAlterTableAddColumn {
    #[new]
    fn new(
        table_name: from_pyobject::IntoIdent,
        column: pyo3::Bound<'_, PyColumn>,
    ) -> pyo3::PyClassInitializer<Self> {
        Self::init(ddl::AlterTableAddColumn {
            table_name: table_name.0,
            column: Box::new(column.get().0.clone()),
        })
    }

    #[getter]
    fn column(slf: pyo3::PyRef<'_, Self>) -> PyColumn {
        PyColumn((*Self::to_inner(&slf).column).clone())
    }
}

#[pyo3::pymethods]
impl PyAlterTableDropColumn {
    #[new]
    fn new(
        table_name: from_pyobject::IntoIdent,
        name: &str,
    ) -> error::Result<pyo3::PyClassInitializer<Self>> {
        Ok(Self::init(ddl::AlterTableDropColumn { table_name: table_name.0, name: name.into() }))
    }

    #[getter]
    fn name(slf: pyo3::PyRef<'_, Self>) -> String {
        Self::to_inner(&slf).name.to_string()
    }
}

#[pyo3::pymethods]
impl PyAlterTableRenameTable {
    #[new]
    fn new(
        table_name: from_pyobject::IntoIdent,
        name: &str,
    ) -> error::Result<pyo3::PyClassInitializer<Self>> {
        Ok(Self::init(ddl::AlterTableRenameTable { table_name: table_name.0, name: name.into() }))
    }

    #[getter]
    fn name(slf: pyo3::PyRef<'_, Self>) -> String {
        Self::to_inner(&slf).name.to_string()
    }
}

#[pyo3::pymethods]
impl PyAlterTableRenameColumn {
    #[new]
    fn new(
        table_name: from_pyobject::IntoIdent,
        from_name: &str,
        to_name: &str,
    ) -> error::Result<pyo3::PyClassInitializer<Self>> {
        Ok(Self::init(ddl::AlterTableRenameColumn {
            table_name: table_name.0,
            from_name: from_name.into(),
            to_name: to_name.into(),
        }))
    }

    #[getter]
    fn from_name(slf: pyo3::PyRef<'_, Self>) -> String {
        Self::to_inner(&slf).from_name.to_string()
    }

    #[getter]
    fn to_name(slf: pyo3::PyRef<'_, Self>) -> String {
        Self::to_inner(&slf).to_name.to_string()
    }
}

#[pyo3::pymethods]
impl PyAlterTableAddConstraint {
    #[new]
    fn new(
        table_name: from_pyobject::IntoIdent,
        constraint: pyo3::Bound<'_, PyConstraint>,
    ) -> pyo3::PyClassInitializer<Self> {
        Self::init(ddl::AlterTableAddConstraint {
            table_name: table_name.0,
            constraint: Box::new(constraint.get().0.clone()),
        })
    }

    #[getter]
    fn constraint(slf: pyo3::PyRef<'_, Self>) -> ddl::Constraint {
        (*Self::to_inner(&slf).constraint).clone()
    }
}

#[pyo3::pymethods]
impl PyAlterTableDropConstraint {
    #[new]
    fn new(
        table_name: from_pyobject::IntoIdent,
        name: &str,
    ) -> error::Result<pyo3::PyClassInitializer<Self>> {
        Ok(Self::init(ddl::AlterTableDropConstraint {
            table_name: table_name.0,
            name: name.into(),
        }))
    }

    #[getter]
    fn name(slf: pyo3::PyRef<'_, Self>) -> String {
        Self::to_inner(&slf).name.to_string()
    }
}

#[pyo3::pymethods]
impl PyCreateType {
    #[new]
    #[pyo3(signature=(name, data_type))]
    fn new(
        name: from_pyobject::IntoIdent,
        data_type: pyutils::BoundObject,
    ) -> error::Result<pyo3::PyClassInitializer<Self>> {
        use pyo3::types::PyAnyMethods;
        use pyo3::types::PyDictMethods;
        use pyo3::types::PyListMethods;

        let data_type_result = unsafe {
            if pyo3::ffi::PyDict_Check(data_type.as_ptr()) == 1 {
                // dict[str, IntoDataType] -> Struct
                let dict_obj = data_type.cast_into_unchecked::<pyo3::types::PyDict>();
                if dict_obj.is_empty() {
                    return Err(error::Error::value_error("struct fields cannot be empty"));
                }

                let mut fields = Vec::with_capacity(dict_obj.len());

                for (key, val) in dict_obj.iter() {
                    let key = key.extract::<String>()?;
                    let val = val.extract::<from_pyobject::IntoDataType>()?;

                    if key.is_empty() {
                        return Err(error::Error::value_error("struct field name cannot be empty"));
                    }

                    fields.push((arcstr::ArcStr::from(key), val.0));
                }

                ddl::CreateTypeDataType::Struct(fields)
            } else if pyo3::ffi::PyList_Check(data_type.as_ptr()) == 1 {
                // list[str] -> Enum
                let list_obj = data_type.cast_into_unchecked::<pyo3::types::PyList>();
                if list_obj.is_empty() {
                    return Err(error::Error::value_error("enum values cannot be empty"));
                }

                let mut values = Vec::with_capacity(list_obj.len());

                for val in list_obj.iter() {
                    let val = val.extract::<String>()?;
                    values.push(arcstr::ArcStr::from(val));
                }

                ddl::CreateTypeDataType::Enum(values)
            } else {
                // str -> Type
                match data_type.extract::<from_pyobject::IntoDataType>() {
                    Ok(x) => ddl::CreateTypeDataType::Type(x.0),
                    Err(err) => match err.kind() {
                        Some(error::ErrorKind::TypeError) => {
                            return Err(error::Error::type_error(format!(
                                "expected str, list[str], or dict[str, str], got {}",
                                pyutils::get_type_name(data_type.py(), data_type.as_ptr())
                            )));
                        }
                        _ => return Err(err),
                    },
                }
            }
        };

        let result = ddl::CreateType { name: name.0, data_type: data_type_result };
        Ok(pyo3::PyClassInitializer::from(PyDataDefinitionLanguage).add_subclass(Self(result)))
    }

    #[getter]
    fn name(&self) -> expr::Expr {
        expr::Expr::new(self.0.name.clone())
    }

    #[getter]
    fn data_type<'py>(
        &self,
        py: pyo3::Python<'py>,
    ) -> pyo3::PyResult<pyo3::Bound<'py, pyo3::PyAny>> {
        use pyo3::types::PyDictMethods;

        match &self.0.data_type {
            ddl::CreateTypeDataType::Type(dt) => {
                Ok(pyo3::types::PyString::new(py, dt.as_str()).into_any())
            }
            ddl::CreateTypeDataType::Enum(values) => unsafe {
                pyutils::iterator_to_list(
                    py,
                    values.len() as isize,
                    values
                        .iter()
                        .map(|col| Ok(pyo3::types::PyString::new(py, col.as_str()).into_ptr())),
                )
            },
            ddl::CreateTypeDataType::Struct(fields) => {
                let dict = pyo3::types::PyDict::new(py);
                for (name, dt) in fields {
                    dict.set_item(name.as_str(), dt.as_str())?;
                }
                Ok(dict.into_any())
            }
        }
    }

    /// Render this statement as raw SQL.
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
impl PyDropType {
    #[new]
    #[pyo3(signature=(name, kind, *, if_exists=false, behavior=None))]
    fn new(
        name: from_pyobject::IntoIdent,
        kind: from_pyobject::IntoFromStr<ddl::DropTypeDataType>,
        if_exists: bool,
        behavior: Option<from_pyobject::IntoFromStr<ddl::DropBehavior>>,
    ) -> pyo3::PyClassInitializer<Self> {
        let result = ddl::DropType {
            name: name.0,
            kind: kind.0,
            if_exists,
            behavior: behavior.map(|x| x.0),
        };

        pyo3::PyClassInitializer::from(PyDataDefinitionLanguage).add_subclass(Self(result))
    }

    #[getter]
    fn name(&self) -> expr::Expr {
        expr::Expr::new(self.0.name.clone())
    }

    #[getter]
    fn kind(&self) -> &'static str {
        self.0.kind.into()
    }

    #[getter]
    fn if_exists(&self) -> bool {
        self.0.if_exists
    }

    #[getter]
    fn behavior(&self) -> Option<&'static str> {
        self.0.behavior.map(Into::into)
    }

    /// Render this statement as raw SQL.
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

#[inline(always)]
fn validate_sequence_bounds(
    increment_by: Option<i64>,
    min_value: Option<i64>,
    max_value: Option<i64>,
) -> error::Result<()> {
    if increment_by == Some(0) {
        return Err(error::Error::value_error("increment_by cannot be zero"));
    }
    if let (Some(min), Some(max)) = (min_value, max_value)
        && min > max
    {
        return Err(error::Error::value_error("min_value cannot be greater than max_value"));
    }
    Ok(())
}

#[pyo3::pymethods]
impl PyCreateSequence {
    #[new]
    #[pyo3(signature=(
        name,
        *,
        if_not_exists=false,
        start_with=None,
        increment_by=None,
        min_value=None,
        max_value=None,
        cycle=None,
        extra=None
    ))]
    #[allow(clippy::too_many_arguments)]
    fn new(
        name: from_pyobject::IntoIdent,
        if_not_exists: bool,
        start_with: Option<i64>,
        increment_by: Option<i64>,
        min_value: Option<i64>,
        max_value: Option<i64>,
        cycle: Option<bool>,
        extra: Option<&str>,
    ) -> error::Result<pyo3::PyClassInitializer<Self>> {
        validate_sequence_bounds(increment_by, min_value, max_value)?;

        let result = ddl::CreateSequence {
            name: name.0,
            if_not_exists,
            start_with,
            increment_by,
            min_value,
            max_value,
            cycle,
            extra: extra.map(arcstr::ArcStr::from),
        };

        Ok(pyo3::PyClassInitializer::from(PyDataDefinitionLanguage).add_subclass(Self(result)))
    }

    #[getter]
    fn name(&self) -> expr::Expr {
        expr::Expr::new(self.0.name.clone())
    }

    #[getter]
    fn if_not_exists(&self) -> bool {
        self.0.if_not_exists
    }

    #[getter]
    fn start_with(&self) -> Option<i64> {
        self.0.start_with
    }

    #[getter]
    fn increment_by(&self) -> Option<i64> {
        self.0.increment_by
    }

    #[getter]
    fn min_value(&self) -> Option<i64> {
        self.0.min_value
    }

    #[getter]
    fn max_value(&self) -> Option<i64> {
        self.0.max_value
    }

    #[getter]
    fn cycle(&self) -> Option<bool> {
        self.0.cycle
    }

    #[getter]
    fn extra(&self) -> Option<&str> {
        self.0.extra.as_deref()
    }

    /// Render this statement as raw SQL.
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
impl PyDropSequence {
    #[new]
    #[pyo3(signature=(name, *, if_exists=false))]
    fn new(
        name: from_pyobject::IntoIdent,
        if_exists: bool,
    ) -> error::Result<pyo3::PyClassInitializer<Self>> {
        let result = ddl::DropSequence { name: name.0, if_exists };

        Ok(pyo3::PyClassInitializer::from(PyDataDefinitionLanguage).add_subclass(Self(result)))
    }

    #[getter]
    fn name(&self) -> expr::Expr {
        expr::Expr::new(self.0.name.clone())
    }

    #[getter]
    fn if_exists(&self) -> bool {
        self.0.if_exists
    }

    /// Render this statement as raw SQL.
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
impl PyAlterSequence {
    #[new]
    #[pyo3(signature=(
        name,
        *,
        if_exists=false,
        start_with=None,
        increment_by=None,
        min_value=None,
        max_value=None,
        cycle=None,
        extra=None
    ))]
    #[allow(clippy::too_many_arguments)]
    fn new(
        name: from_pyobject::IntoIdent,
        if_exists: bool,
        start_with: Option<i64>,
        increment_by: Option<i64>,
        min_value: Option<i64>,
        max_value: Option<i64>,
        cycle: Option<bool>,
        extra: Option<&str>,
    ) -> error::Result<pyo3::PyClassInitializer<Self>> {
        if start_with.is_none()
            && increment_by.is_none()
            && min_value.is_none()
            && max_value.is_none()
            && cycle.is_none()
            && extra.is_none()
        {
            return Err(error::Error::value_error(
                "at least one sequence option or extra clause must be specified",
            ));
        }

        validate_sequence_bounds(increment_by, min_value, max_value)?;

        let result = ddl::AlterSequence {
            name: name.0,
            if_exists,
            start_with,
            increment_by,
            min_value,
            max_value,
            cycle,
            extra: extra.map(arcstr::ArcStr::from),
        };

        Ok(pyo3::PyClassInitializer::from(PyDataDefinitionLanguage).add_subclass(Self(result)))
    }

    #[getter]
    fn name(&self) -> expr::Expr {
        expr::Expr::new(self.0.name.clone())
    }

    #[getter]
    fn if_exists(&self) -> bool {
        self.0.if_exists
    }

    #[getter]
    fn start_with(&self) -> Option<i64> {
        self.0.start_with
    }

    #[getter]
    fn increment_by(&self) -> Option<i64> {
        self.0.increment_by
    }

    #[getter]
    fn min_value(&self) -> Option<i64> {
        self.0.min_value
    }

    #[getter]
    fn max_value(&self) -> Option<i64> {
        self.0.max_value
    }

    #[getter]
    fn cycle(&self) -> Option<bool> {
        self.0.cycle
    }

    #[getter]
    fn extra(&self) -> Option<&str> {
        self.0.extra.as_deref()
    }

    /// Render this statement as raw SQL.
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
