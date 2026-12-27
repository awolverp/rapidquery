//! Python exception definitions and `crate::error::Error -> PyErr` conversion.

use crate::error;

pyo3::create_exception!(
    rapidquery.exceptions,
    RapidqueryError,
    pyo3::exceptions::PyException,
    "Base class of all rapidquery custom errors: `SerializeError`, `WriteSQLError`"
);
pyo3::create_exception!(
    rapidquery.exceptions,
    SerializeError,
    RapidqueryError,
    r#"A serializer returned an error, maybe because:
- Developer tried to serialize a value into wrong SQL data type,
- or an overflow error occured while serializing the value."#
);
pyo3::create_exception!(
    rapidquery.exceptions,
    WriteSQLError,
    RapidqueryError,
    r#"There's a problem to render and write SQL for an AST, maybe because:
- Dialect does not support something in that,
- or you're trying to create an invalid SQL and we cannot correct it"#
);

impl From<error::Error> for pyo3::PyErr {
    fn from(err: error::Error) -> Self {
        match *err.data {
            error::ErrorData::Python(pyerr) => pyerr,
            error::ErrorData::Message { message, kind } => match kind {
                error::ErrorKind::SerializeError => SerializeError::new_err(message),
                error::ErrorKind::WriteSQLError => WriteSQLError::new_err(message),
                error::ErrorKind::TypeError => pyo3::exceptions::PyTypeError::new_err(message),
                error::ErrorKind::ValueError => pyo3::exceptions::PyValueError::new_err(message),
                error::ErrorKind::IndexError => pyo3::exceptions::PyIndexError::new_err(message),
            },
        }
    }
}
