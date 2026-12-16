//! Allocation-free SQL data type normalizer and classifier.
//!
//! [`detect_data_type_kind`] normalizes a user-supplied type string (stripping
//! modifiers, parameter lists `(..)`, array suffixes, and `PG_CATALOG.`) in a
//! single byte pass into a small fixed stack buffer before parsing it via
//! [`DataTypeKindProtocol`].

pub trait DataTypeKindProtocol: std::str::FromStr {
    fn array() -> Self;
    fn interval() -> Self;
    fn unknown() -> Self;
}

/// Detects the `raw` data type kind, and returns `(P, is_parameterized)`
///
/// Normalization, in one pass over the bytes:
/// - text inside `(..)`, `[..]` and `<..>` is skipped (quotes inside are
///   respected, so `ENUM('a)', 'b')` works); `(` at top level sets
///   `is_parameterized`, `[` marks an array;
/// - whitespace runs become one space, ASCII letters are uppercased;
/// - a trailing `ARRAY`, and `UNSIGNED` / `SIGNED` / `ZEROFILL`, are removed;
/// - a leading `PG_CATALOG.` is removed.
#[must_use]
#[cfg_attr(feature = "nightly", optimize(speed))]
pub fn detect_data_type_kind<P: DataTypeKindProtocol>(raw: &str) -> (P, bool) {
    let mut buf = NormBuf::new();
    let mut nesting = Nesting::default();
    let mut pending_space = false;
    let mut is_parameterized = false;
    let mut is_array = false;

    for &b in raw.as_bytes() {
        if nesting.is_inside() {
            nesting.feed(b);
            continue;
        }

        match b {
            b'(' | b'[' | b'<' => {
                is_parameterized |= b == b'(';
                is_array |= b == b'[';
                nesting.enter();
                pending_space = true;
            }
            _ if b.is_ascii_whitespace() => pending_space = true,
            _ => {
                if std::mem::take(&mut pending_space) && buf.len > 0 {
                    buf.push(b' ');
                }
                buf.push(b.to_ascii_uppercase());
            }
        }
    }

    (classify(&buf, is_array), is_parameterized)
}

const NORM_BUF: usize = 48;
const MODIFIER_SUFFIXES: [&str; 3] = [" UNSIGNED", " SIGNED", " ZEROFILL"];

/// Fixed-capacity byte buffer that records overflow instead of panicking.
struct NormBuf {
    bytes: [u8; NORM_BUF],
    len: usize,
    overflowed: bool,
}

impl NormBuf {
    #[inline]
    const fn new() -> Self {
        Self { bytes: [0; NORM_BUF], len: 0, overflowed: false }
    }

    #[inline(always)]
    fn push(&mut self, b: u8) {
        match self.bytes.get_mut(self.len) {
            Some(slot) => {
                *slot = b;
                self.len += 1;
            }
            None => self.overflowed = true,
        }
    }

    #[inline(always)]
    fn as_bytes(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
}

/// Tracks bracket depth and quoting while skipping `(..)`, `[..]` and `<..>`.
#[derive(Default)]
struct Nesting {
    depth: u32,
    quote: Option<u8>,
    escaped: bool,
}

impl Nesting {
    #[inline(always)]
    fn is_inside(&self) -> bool {
        self.depth > 0
    }

    #[inline(always)]
    fn enter(&mut self) {
        self.depth = 1;
    }

    /// Consumes one byte while inside brackets.
    #[inline(always)]
    fn feed(&mut self, b: u8) {
        if let Some(quote) = self.quote {
            if std::mem::take(&mut self.escaped) {
                return;
            }
            match b {
                b'\\' => self.escaped = true,
                _ if b == quote => self.quote = None,
                _ => {}
            }
            return;
        }

        match b {
            b'\'' | b'"' | b'`' => self.quote = Some(b),
            b'(' | b'[' | b'<' => self.depth += 1,
            b')' | b']' | b'>' => self.depth -= 1,
            _ => {}
        }
    }
}

/// Kept out of line so the byte-scanning loop in `detect` stays small.
#[inline(never)]
fn classify<P: DataTypeKindProtocol>(buf: &NormBuf, is_array: bool) -> P {
    // Non-ASCII bytes are kept as-is by the scan, so this fails for them.
    let Ok(mut name) = std::str::from_utf8(buf.as_bytes()) else {
        return P::unknown();
    };

    // `INT ARRAY` or `INT[]`
    if is_array || name.ends_with(" ARRAY") {
        return P::array();
    }
    if buf.overflowed {
        return P::interval();
    }

    // `INT UNSIGNED`, `INT(10) UNSIGNED ZEROFILL`
    while let Some(rest) =
        MODIFIER_SUFFIXES.into_iter().find_map(|suffix| name.strip_suffix(suffix))
    {
        name = rest;
    }

    let name = name.strip_prefix("PG_CATALOG.").unwrap_or(name);

    // `INTERVAL`, `INTERVAL YEAR TO MONTH`, ...
    if name.split(' ').next() == Some("INTERVAL") {
        return P::interval();
    }

    name.parse().unwrap_or(P::unknown())
}
