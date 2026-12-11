//! Python `__repr__` formatting trait for AST nodes.

mod ddl;
mod expr;

pub trait PythonRepr {
    type Error;

    /// Generates Python `__repr__` output
    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error>;
}
