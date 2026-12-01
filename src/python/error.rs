use crate::error;

impl From<error::IdentParseError> for pyo3::PyErr {
    fn from(err: error::IdentParseError) -> Self {
        pyo3::exceptions::PyValueError::new_err(err.to_string())
    }
}

impl From<error::DialectError> for pyo3::PyErr {
    fn from(err: error::DialectError) -> Self {
        pyo3::exceptions::PyNotImplementedError::new_err(err.to_string())
    }
}

impl From<error::RenderError> for pyo3::PyErr {
    fn from(err: error::RenderError) -> Self {
        match err {
            error::RenderError::InvalidCustomTemplate { .. } => {
                pyo3::exceptions::PyValueError::new_err(err.to_string())
            }
            _ => pyo3::exceptions::PyNotImplementedError::new_err(err.to_string()),
        }
    }
}

impl From<error::SerializeError> for pyo3::PyErr {
    fn from(err: error::SerializeError) -> Self {
        match err {
            error::SerializeError::TypeMismatch { .. } => {
                pyo3::exceptions::PyTypeError::new_err(err.to_string())
            }
            error::SerializeError::InvalidValue { .. } => {
                pyo3::exceptions::PyValueError::new_err(err.to_string())
            }
            error::SerializeError::Python(e) => e,
        }
    }
}

impl From<error::ExtractError> for pyo3::PyErr {
    fn from(err: error::ExtractError) -> Self {
        match err {
            error::ExtractError::TypeMismatch { .. }
            | error::ExtractError::ProtocolTypeMismatch { .. } => {
                pyo3::exceptions::PyTypeError::new_err(err.to_string())
            }
            error::ExtractError::MatchingVariantNotFound { .. } => {
                pyo3::exceptions::PyValueError::new_err(err.to_string())
            }
            error::ExtractError::Python(e) => e,
        }
    }
}

impl From<error::Error> for pyo3::PyErr {
    fn from(err: error::Error) -> Self {
        match err {
            error::Error::Ident(e) => e.into(),
            error::Error::Dialect(e) => e.into(),
            error::Error::Render(e) => e.into(),
            error::Error::Serialize(e) => e.into(),
            error::Error::Extract(e) => e.into(),
            error::Error::Python(e) => e,
        }
    }
}
