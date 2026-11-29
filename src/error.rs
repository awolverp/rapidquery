//! Error types for the crate.

/// Generates one-line `pub(crate)` constructors for struct-like variants.
///
/// Every argument is `impl Into<FieldType>`, so `&str` -> `String` etc. just works.
macro_rules! ctors {
    (
        $ty:ident {
            $(
                $fn:ident => $variant:ident {
                    $( $field:ident : $field_ty:ty ),* $(,)?
                }
            ),* $(,)?
        }
    ) => {
        impl $ty {
            $(
                #[allow(dead_code)]
                #[inline(never)]
                #[cold]
                pub(crate) fn $fn($( $field: impl Into<$field_ty> ),*) -> Self {
                    Self::$variant { $( $field: $field.into() ),* }
                }
            )*
        }
    };
}

/// Why building an [`Ident`] failed.
#[derive(Debug, Clone, thiserror::Error)]
#[non_exhaustive]
pub enum IdentParseError {
    #[error("identifier is empty")]
    Empty,
    #[error("identifier has an empty part")]
    EmptyChunk,
    #[error("identifier has too many parts")]
    TooManyParts,
    #[error("asterisk must be the last identifier part")]
    AsteriskNotLast,
    #[error(
        "unquoted identifier {0:?} is not a simple ASCII name; expected [A-Za-z_][A-Za-z0-9_]*"
    )]
    InvalidUnquoted(arcstr::ArcStr),
}

/// Why a dialect capability check failed.
#[derive(Debug, Clone, thiserror::Error)]
#[non_exhaustive]
pub enum DialectError {
    #[error("{kind} literals are not supported by this dialect{}", fmt_hint(.hint))]
    UnsupportedLiteral { kind: &'static str, hint: Option<&'static str> },
}

fn fmt_hint(hint: &Option<&'static str>) -> String {
    match hint {
        Some(h) => format!(" (hint: {h})"),
        None => String::new(),
    }
}

impl DialectError {
    pub(crate) fn unsupported_literal(kind: &'static str) -> Self {
        Self::UnsupportedLiteral { kind, hint: None }
    }

    pub(crate) fn unsupported_literal_with_hint(kind: &'static str, hint: &'static str) -> Self {
        Self::UnsupportedLiteral { kind, hint: Some(hint) }
    }
}

/// Why rendering failed.
#[derive(Debug, Clone, thiserror::Error)]
#[non_exhaustive]
pub enum RenderError {
    #[error("{data_type} data type is not supported by this dialect")]
    UnsupportedDataType { data_type: String },

    #[error("this dialect expects at least {min} items for a tuple expression")]
    TupleMinLength { min: u8 },

    #[error("{operator} operator is not supported by this dialect")]
    UnsupportedOperator { operator: String },

    #[error("{feature} feature is not supported by this dialect")]
    UnsupportedFeature { feature: String },

    #[error("invalid custom template: {used} placeholders != {args} arguments")]
    InvalidCustomTemplate { used: usize, args: usize },
}

ctors!(
    RenderError {
        unsupported_data_type => UnsupportedDataType { data_type: String },
        tuple_min_length => TupleMinLength { min: u8 },
        unsupported_operator => UnsupportedOperator { operator: String },
        unsupported_feature => UnsupportedFeature { feature: String },
        invalid_custom_template => InvalidCustomTemplate { used: usize, args: usize },
    }
);

/// Why serialization failed.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum SerializeError {
    #[error("expected {expected} for serialization, got {got} (serializer: {serializer})")]
    TypeMismatch { expected: &'static str, got: String, serializer: &'static str },
    #[error("{message} (value: {value}, serializer: {serializer})")]
    InvalidValue { message: &'static str, value: String, serializer: &'static str },
    #[error(transparent)]
    Python(#[from] pyo3::PyErr),
}

ctors!(
    SerializeError {
        type_mismatch => TypeMismatch { expected: &'static str, got: String, serializer: &'static str },
        invalid_value => InvalidValue { message: &'static str, value: String, serializer: &'static str },
    }
);

impl From<pyo3::CastIntoError<'_>> for SerializeError {
    fn from(err: pyo3::CastIntoError<'_>) -> Self {
        pyo3::PyErr::from(err).into()
    }
}

/// Why serialization failed.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ExtractError {
    #[error("expected {expected}, got {got}")]
    TypeMismatch { expected: &'static str, got: String },
    #[error("we expects {expected} from {attribute} protocol, got {got}")]
    ProtocolTypeMismatch { attribute: &'static str, expected: &'static str, got: String },
    #[error("invalid value: {got}")]
    MatchingVariantNotFound { got: String },
    #[error(transparent)]
    Python(#[from] pyo3::PyErr),
}

ctors!(
    ExtractError {
        type_mismatch => TypeMismatch { expected: &'static str, got: String },
        protocol_type_mismatch => ProtocolTypeMismatch { attribute: &'static str, expected: &'static str, got: String },
        matching_variant_not_found => MatchingVariantNotFound { got: String },
    }
);

impl From<pyo3::CastIntoError<'_>> for ExtractError {
    fn from(err: pyo3::CastIntoError<'_>) -> Self {
        pyo3::PyErr::from(err).into()
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    #[error(transparent)]
    Ident(#[from] IdentParseError),
    #[error(transparent)]
    Dialect(#[from] DialectError),
    #[error(transparent)]
    Serialize(#[from] SerializeError),
    #[error(transparent)]
    Render(#[from] RenderError),
    #[error(transparent)]
    Extract(#[from] ExtractError),
    #[error(transparent)]
    Python(#[from] pyo3::PyErr),
}

impl From<pyo3::CastIntoError<'_>> for Error {
    fn from(err: pyo3::CastIntoError<'_>) -> Self {
        pyo3::PyErr::from(err).into()
    }
}
