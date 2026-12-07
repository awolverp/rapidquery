//! Raw SQL data type AST node.

/// SQL data type.
///
/// ```ignore
/// use rapidquery::ast::data_type::DataType;
///
/// let ty = DataType::from("varchar(16)");
/// assert_eq!(ty.as_str(), "varchar(16)");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct DataType(arcstr::ArcStr);

impl DataType {
    /// Stores `value` exactly as given.
    pub fn new(value: impl Into<arcstr::ArcStr>) -> Self {
        Self(value.into())
    }

    /// The original spelling.
    #[inline]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for DataType {
    #[inline]
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

impl From<String> for DataType {
    #[inline]
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

impl From<arcstr::ArcStr> for DataType {
    #[inline]
    fn from(value: arcstr::ArcStr) -> Self {
        Self::new(value)
    }
}

impl AsRef<str> for DataType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl From<DataType> for String {
    #[inline]
    fn from(val: DataType) -> Self {
        val.0.to_string()
    }
}

impl From<DataType> for arcstr::ArcStr {
    #[inline]
    fn from(val: DataType) -> Self {
        val.0
    }
}
