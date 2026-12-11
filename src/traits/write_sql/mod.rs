//! SQL rendering trait and writer implementations.

use rapidquery_internal::pyutils;
use rapidquery_internal::write::RqWrite;

use crate::dialects;
use crate::error;

use super::serialize;

mod data_type;
mod ddl;
mod expr;

pub type PrepareParams = Vec<pyutils::PyObject>;

/// Destination for [`WriteSQL`].
///
/// [`Buffered`] inlines values. [`Parameterized`] binds them. Other methods
/// only append text.
pub trait SQLWriter: RqWrite {
    /// Python token this writer was built with.
    ///
    /// pyo3::Python lifetime is detached from `self`.
    fn py(&self) -> pyo3::Python<'static>;

    /// Raw (`SqlBuf`): `None` → `NULL`, else `serializer.serialize` into the
    /// SQL buffer. Prepared: bind `object` as a placeholder; `serializer` is
    /// unused.
    fn write_value<S: serialize::Serialize>(
        &mut self,
        dialect: &dialects::Dialect,
        serializer: &S,
        object: &pyutils::PyObject,
    ) -> Result<(), error::Error>;
}

/// Render `self` into `out`. The writer chooses literal vs placeholder for values.
/// Does not consume the `self`.
pub trait WriteSQL {
    fn write_sql<W: SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), error::Error>;
}

/// SQL buffer that inlines values. It does not keep a parameter list.
///
/// Build one with a Python token, append text through [`SQLWriter`], then take
/// the string with [`Self::into_string`].
pub struct Buffered<'py> {
    py: pyo3::Python<'py>,
    sql: String,
}

/// SQL text plus the Python objects bound for each placeholder.
///
/// [`std::fmt::Write`] appends text. [`Self::push_param`] appends a placeholder
/// and stores the object. Numbering starts at 1.
pub struct Parameterized<'py> {
    py: pyo3::Python<'py>,
    sql: String,
    /// FIXME(awolverp): Deduplicate values when dialect allows us
    ///                  to reduce memory usage and improve readability.
    params: PrepareParams,
    next_id: usize,
}

impl<'py> Buffered<'py> {
    /// Creates a new [`Buffered`]
    #[inline]
    pub fn new(py: pyo3::Python<'py>) -> Self {
        Self { py, sql: String::new() }
    }

    /// Creates a new [`Buffered`] with at least the specified capacity.
    #[inline]
    pub fn with_capacity(py: pyo3::Python<'py>, capacity: usize) -> Self {
        Self { py, sql: String::with_capacity(capacity) }
    }

    /// Creates a new [`Buffered`] with at least the specified capacity,
    /// then immediately renders the `stmt`.
    #[inline]
    pub fn from_write_sql<T>(
        py: pyo3::Python<'py>,
        capacity: usize,
        stmt: &T,
        dialect: &dialects::Dialect,
    ) -> Result<Self, error::Error>
    where
        T: WriteSQL,
    {
        let mut slf = Self::with_capacity(py, capacity);
        stmt.write_sql(dialect, &mut slf)?;
        Ok(slf)
    }

    /// Consumes `self` and returns generated SQL string.
    #[inline]
    pub fn into_string(self) -> String {
        self.sql
    }
}

impl RqWrite for Buffered<'_> {
    #[inline]
    fn write(&mut self, val: char) {
        self.sql.write(val);
    }

    #[inline]
    fn write_str(&mut self, val: &str) {
        self.sql.write_str(val);
    }
}

impl SQLWriter for Buffered<'_> {
    #[inline]
    fn py(&self) -> pyo3::Python<'static> {
        unsafe { std::mem::transmute(self.py) }
    }

    #[inline]
    fn write_value<S: serialize::Serialize>(
        &mut self,
        dialect: &dialects::Dialect,
        serializer: &S,
        object: &pyutils::PyObject,
    ) -> Result<(), error::Error> {
        use pyo3::types::PyAnyMethods;

        let bound = object.bind(self.py);
        if bound.is_none() {
            self.sql.push_str("NULL");
            return Ok(());
        }
        serializer.serialize(dialect, bound, &mut self.sql)?;
        Ok(())
    }
}

impl<'py> Parameterized<'py> {
    /// Creates a new [`Parameterized`].
    #[inline]
    pub fn new(py: pyo3::Python<'py>) -> Self {
        Self { py, sql: String::new(), params: PrepareParams::new(), next_id: 1 }
    }

    /// Creates a new [`Parameterized`] with at least the specified capacity.
    #[inline]
    pub fn with_capacity(py: pyo3::Python<'py>, capacity: usize) -> Self {
        Self { py, sql: String::with_capacity(capacity), params: PrepareParams::new(), next_id: 1 }
    }

    /// Creates a new [`Parameterized`] with at least the specified capacity,
    /// then immediately renders the `stmt`.
    #[inline]
    pub fn from_write_sql<T>(
        py: pyo3::Python<'py>,
        capacity: usize,
        stmt: &T,
        dialect: &dialects::Dialect,
    ) -> Result<Self, error::Error>
    where
        T: WriteSQL,
    {
        let mut slf = Self::with_capacity(py, capacity);
        stmt.write_sql(dialect, &mut slf)?;
        Ok(slf)
    }

    /// Consumes `self` and returns generated SQL string with parameters.
    #[inline]
    pub fn into_parts(self) -> (String, PrepareParams) {
        (self.sql, self.params)
    }
}

impl Parameterized<'_> {
    /// Register `param` and append its placeholder to the SQL in one step.
    #[inline]
    pub fn push_param(
        &mut self,
        dialect: &dialects::Dialect,
        param: pyutils::PyObject,
    ) -> &mut Self {
        use crate::dialects::DialectExt;

        dialect.config().placeholder.write_to(&mut self.sql, |_, out| out.write_int(self.next_id));

        self.next_id += 1;
        self.params.push(param);
        self
    }
}

impl<'py> RqWrite for Parameterized<'py> {
    #[inline]
    fn write(&mut self, val: char) {
        self.sql.write(val);
    }

    #[inline]
    fn write_str(&mut self, val: &str) {
        self.sql.write_str(val);
    }
}

impl SQLWriter for Parameterized<'_> {
    #[inline]
    fn py(&self) -> pyo3::Python<'static> {
        unsafe { std::mem::transmute(self.py) }
    }

    #[inline]
    fn write_value<S: serialize::Serialize>(
        &mut self,
        dialect: &dialects::Dialect,
        _serializer: &S,
        object: &pyutils::PyObject,
    ) -> Result<(), error::Error> {
        self.push_param(dialect, object.clone_ref(self.py));
        Ok(())
    }
}

/// Write each item in order, writing `separator` between them
/// (not before the first or after the last).
///
/// Use `","` / `", "` for lists and `" AND "` / `" OR "` for predicates.
#[cfg_attr(feature = "nightly", optimize(speed))]
pub fn write_separated<'a, T, W>(
    dialect: &dialects::Dialect,
    out: &mut W,
    items: impl IntoIterator<Item = &'a T>,
    separator: &str,
) -> Result<(), error::Error>
where
    T: WriteSQL + 'a,
    W: SQLWriter,
{
    let mut first = true;
    for item in items {
        if !first {
            out.write_str(separator);
        }
        first = false;
        item.write_sql(dialect, out)?;
    }
    Ok(())
}

/// Works like [`write_separated`], but uses `dialects::Dialect::write_identifier`
/// instead of `write_sql`.
#[cfg_attr(feature = "nightly", optimize(speed))]
pub fn write_identifiers<'a, D, W>(
    dialect: &D,
    out: &mut W,
    items: impl IntoIterator<Item = &'a str>,
    separator: &str,
) where
    D: dialects::DialectExt,
    W: SQLWriter,
{
    let mut first = true;
    for item in items {
        if !first {
            out.write_str(separator);
        }
        first = false;
        dialect.write_identifier(out, item);
    }
}
