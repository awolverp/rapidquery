//! Dotted SQL identifier AST types ([`Ident`] and [`IdentPart`]).
//!
//! Uses `SmallVec<[IdentPart; 1]>` so single-part columns and `table.column`
//! pairs avoid heap allocation, while supporting up to [`Ident::MAX_PARTS`]
//! segments.

use crate::error;

/// One segment of a dotted identifier.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum IdentPart {
    /// Identifier that should be quoted and escaped for the dialect.
    Quote(arcstr::ArcStr),
    /// Identifier emitted without delimiters. Must be a simple ASCII name.
    Unquote(arcstr::ArcStr),
    /// SQL wildcard `*`.
    Asterisk,
}

impl IdentPart {
    /// Quoted part whose body is `s`.
    ///
    /// `"*"` is a quoted identifier named star, not [`IdentPart::Asterisk`].
    pub fn quoted(s: impl AsRef<str>) -> error::Result<Self> {
        let s = s.as_ref();
        if s.is_empty() {
            return Err(error::Error::value_error("identifier has an empty part"));
        }
        Ok(Self::Quote(arcstr::ArcStr::from(s)))
    }

    /// Unquoted part whose body is `s`.
    ///
    /// Rejects anything that is not `[A-Za-z_][A-Za-z0-9_]*`.
    pub fn unquoted(s: impl AsRef<str>) -> error::Result<Self> {
        let s = s.as_ref();
        if s.is_empty() {
            return Err(error::Error::value_error("identifier has an empty part"));
        }
        if !is_safe_unquoted(s) {
            return Err(error::Error::value_error(format!(
                "unquoted identifier {s:?} is not a simple ASCII name; expected [A-Za-z_][A-Za-z0-9_]*"
            )));
        }
        Ok(Self::Unquote(arcstr::ArcStr::from(s)))
    }
}

impl<S: AsRef<str>> From<S> for IdentPart {
    /// `"*"` becomes [`IdentPart::Asterisk`]. Any other string is quoted.
    ///
    /// Empty chunks are not rejected here. `<Ident as std::str::FromStr>::from_str` checks those first.
    fn from(value: S) -> Self {
        let s = value.as_ref();
        if s == "*" { IdentPart::Asterisk } else { IdentPart::Quote(arcstr::ArcStr::from(s)) }
    }
}

impl PartialEq<&str> for IdentPart {
    fn eq(&self, other: &&str) -> bool {
        match self {
            Self::Quote(x) => x.as_str() == *other,
            Self::Unquote(x) => x.as_str() == *other,
            Self::Asterisk => "*" == *other,
        }
    }
}

/// One or more identifier parts, joined with `.` when rendered.
///
/// A validated ident is never empty and holds at most [`Ident::MAX_PARTS`] parts.
/// [`IdentPart::Asterisk`] is legal only as the last part.
///
/// ```ignore
/// use std::str::FromStr;
///
/// use rapidquery::ast::expr::Ident;
///
/// let ident = Ident::from_str("users.id").unwrap();
/// assert_eq!(ident.len(), 2);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ident(smallvec::SmallVec<[IdentPart; 1]>);

/// `[A-Za-z_][A-Za-z0-9_]*`. Empty string is not safe.
fn is_safe_unquoted(s: &str) -> bool {
    let mut bytes = s.bytes();
    let Some(first) = bytes.next() else {
        return false;
    };
    if !first.is_ascii_alphabetic() && first != b'_' {
        return false;
    }
    bytes.all(|c| c.is_ascii_alphanumeric() || c == b'_')
}

impl Ident {
    /// Maximum number of dotted parts.
    pub const MAX_PARTS: usize = 10;

    /// Expression precedence
    #[inline(always)]
    pub fn precedence(&self) -> u8 {
        0
    }

    /// Borrowed parts in order.
    #[inline(always)]
    pub fn parts(&self) -> &[IdentPart] {
        &self.0
    }

    /// Number of parts. Always ≥ 1 for a successfully built `Ident`.
    #[inline(always)]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// `true` when there are no parts. Unreachable for a validated `Ident`.
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Consume and yield the parts.
    #[inline(always)]
    pub fn into_parts(self) -> smallvec::SmallVec<[IdentPart; 1]> {
        self.0
    }

    /// Build from parts. Composition only: empty ident, empty chunk,
    /// [`MAX_PARTS`](Self::MAX_PARTS), asterisk-not-last.
    ///
    /// Unquoted charset is enforced by [`IdentPart::unquoted`], not here.
    #[cfg_attr(feature = "nightly", optimize(speed))]
    pub fn from_parts(iter: impl IntoIterator<Item = IdentPart>) -> error::Result<Self> {
        let mut parts = smallvec::SmallVec::<[IdentPart; 1]>::new();

        for part in iter {
            if let Some(IdentPart::Asterisk) = parts.last() {
                return Err(error::Error::value_error("asterisk must be the last identifier part"));
            }
            if parts.len() >= Self::MAX_PARTS {
                // This is very rare
                std::hint::cold_path();
                return Err(error::Error::value_error("identifier has too many parts"));
            }
            match &part {
                IdentPart::Quote(name) | IdentPart::Unquote(name) if name.is_empty() => {
                    return Err(error::Error::value_error("identifier has an empty part"));
                }
                IdentPart::Quote(_) | IdentPart::Unquote(_) | IdentPart::Asterisk => {}
            }
            parts.push(part);
        }

        if parts.is_empty() {
            return Err(error::Error::value_error("identifier is empty"));
        }

        Ok(Self(parts))
    }
}

impl From<IdentPart> for Ident {
    fn from(value: IdentPart) -> Self {
        Self(smallvec::smallvec![value])
    }
}

impl std::str::FromStr for Ident {
    type Err = error::Error;

    #[cfg_attr(feature = "nightly", optimize(speed))]
    fn from_str(s: &str) -> error::Result<Self> {
        if s.is_empty() {
            return Err(error::Error::value_error("identifier is empty"));
        }

        let mut parts = smallvec::SmallVec::<[IdentPart; 1]>::new();

        for chunk in s.splitn(Self::MAX_PARTS + 1, '.') {
            if chunk.is_empty() {
                return Err(error::Error::value_error("identifier has an empty part"));
            }
            if parts.len() >= Self::MAX_PARTS {
                return Err(error::Error::value_error("identifier has too many parts"));
            }
            // A bare `*` only makes sense as the final part (e.g. `table.*`).
            // If another part follows, demote the previous `*` to a quoted star.
            if let Some(last) = parts.last_mut()
                && matches!(last, IdentPart::Asterisk)
            {
                *last = IdentPart::Quote(arcstr::ArcStr::from("*"));
            }
            parts.push(chunk.into());
        }

        Ok(Self(parts))
    }
}
