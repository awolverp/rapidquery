//! Error types for the crate.

/// High-level error categories
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ErrorKind {
    // Custom exceptions
    /// A serializer returned an error, maybe because:
    /// - Developer tried to serialize a value into wrong SQL data type,
    /// - or an overflow error occured while serializing the value.
    SerializeError,
    /// There's a problem to render and write SQL for an AST, maybe because:
    /// - Dialect does not support something in that,
    /// - or you're trying to create an invalid SQL and we cannot correct it
    WriteSQLError,

    // Native exceptions
    IndexError,
    TypeError,
    ValueError,
}

/// Unified error type data
///
/// You must not use [`ErrorData`] directly. Use [`Error`] methods instead.
#[derive(Debug)]
pub enum ErrorData {
    Message { message: String, kind: ErrorKind },
    Python(pyo3::PyErr),
}

/// The unified error type for the crate.
#[derive(Debug)]
pub struct Error {
    /// You must not use this field directly.
    pub data: Box<ErrorData>,
}

/// Shorthand for `std::result::Result<T, Error>`
pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    /// Creates a new [`Error`]
    #[cold]
    #[inline(never)]
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self { data: Box::new(ErrorData::Message { message: message.into(), kind }) }
    }

    /// Shorthand for `Self::new(ErrorKind::SerializeError, message)`
    #[cold]
    #[inline(never)]
    pub fn serialize_error(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::SerializeError, message)
    }

    /// Shorthand for `Self::new(ErrorKind::WriteSQLError, message)`
    #[cold]
    #[inline(never)]
    pub fn write_sql_error(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::WriteSQLError, message)
    }

    /// Shorthand for `Self::new(ErrorKind::IndexError, message)`
    #[cold]
    #[inline(never)]
    pub fn index_error(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::IndexError, message)
    }

    /// Shorthand for `Self::new(ErrorKind::TypeError, message)`
    #[cold]
    #[inline(never)]
    pub fn type_error(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::TypeError, message)
    }

    /// Shorthand for `Self::new(ErrorKind::ValueError, message)`
    #[cold]
    #[inline(never)]
    pub fn value_error(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::ValueError, message)
    }

    #[inline(always)]
    pub fn kind(&self) -> Option<ErrorKind> {
        match &*self.data {
            ErrorData::Message { kind, .. } => Some(*kind),
            ErrorData::Python(_) => None,
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &*self.data {
            ErrorData::Message { message, .. } => f.write_str(message),
            ErrorData::Python(err) => std::fmt::Display::fmt(err, f),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &*self.data {
            ErrorData::Python(err) => Some(err),
            ErrorData::Message { .. } => None,
        }
    }
}

impl From<pyo3::PyErr> for Error {
    #[cold]
    fn from(err: pyo3::PyErr) -> Self {
        Self { data: Box::new(ErrorData::Python(err)) }
    }
}

impl From<pyo3::CastIntoError<'_>> for Error {
    #[cold]
    fn from(err: pyo3::CastIntoError<'_>) -> Self {
        pyo3::PyErr::from(err).into()
    }
}
