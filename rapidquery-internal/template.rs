//! Allocation-conscious string templates that write directly to a [`write::RqWrite`].

use super::write;

const DEFAULT_MAX: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Matches {
    start: u16,
    end: u16,
}

impl Matches {
    pub const fn empty() -> Self {
        Self { start: 0, end: 0 }
    }
}

/// A small, allocation-conscious template that expands `{key}` placeholders.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Template<const MAX: usize = DEFAULT_MAX> {
    tmpl: &'static str,
    matches: [Matches; MAX],
    matches_len: u8,
}

impl<const MAX: usize> Template<MAX> {
    #[inline(always)]
    pub const fn as_str(&self) -> &str {
        self.tmpl
    }

    #[inline(always)]
    pub const fn is_empty(&self) -> bool {
        self.tmpl.is_empty()
    }

    #[cold]
    pub const fn empty() -> Self {
        Self { tmpl: "", matches: [Matches::empty(); MAX], matches_len: 0 }
    }

    /// Parses a template string, locating every non-empty `{key}` placeholder.
    ///
    /// # Panics
    ///
    /// - If the template is longer than 256 bytes.
    /// - If more than `MAX` placeholders are found.
    #[cold]
    pub const fn new(tmpl: &'static str) -> Self {
        if tmpl.len() > 256 {
            panic!("template is too long (maximum is 256 characters)");
        }

        let bytes = tmpl.as_bytes();
        let mut matches = [Matches::empty(); MAX];
        let mut matches_len = 0u8;
        let mut i = 0;

        // find `{`
        while i < bytes.len() {
            if bytes[i] == b'{' {
                // find `{`
                let mut j = i + 1;
                while j < bytes.len() && bytes[j] != b'}' {
                    j += 1;
                }

                if j < bytes.len() && bytes[j] == b'}' {
                    matches[matches_len as usize] =
                        Matches { start: i as u16, end: (j + 1) as u16 };

                    matches_len += 1;
                    i = j + 1;
                    continue;
                }
            }
            i += 1;
        }

        Self { tmpl, matches, matches_len }
    }

    /// Writes the expanded template to `out`.
    ///
    /// `fill` is called for each placeholder with its key name and the writer.
    /// It is responsible for writing the replacement (or nothing).
    #[inline]
    pub fn write_to_result<E, F, W>(&self, out: &mut W, mut fill: F) -> Result<(), E>
    where
        W: write::RqWrite,
        F: FnMut(&'static str, &mut W) -> Result<(), E>,
    {
        let s = self.tmpl;
        let mut last: u16 = 0;

        let mut idx = 0;
        while idx < self.matches_len as usize {
            let m = &self.matches[idx];
            if last < m.start {
                out.write_str(&s[last as usize..m.start as usize]);
            }

            fill(&s[(m.start + 1) as usize..(m.end - 1) as usize], out)?;

            last = m.end;
            idx += 1;
        }

        if (last as usize) < s.len() {
            out.write_str(&s[last as usize..]);
        }

        Ok(())
    }

    /// Writes the expanded template to `out`.
    ///
    /// `fill` is called for each placeholder with its key name and the writer.
    /// It is responsible for writing the replacement (or nothing).
    #[inline]
    pub fn write_to<F, W>(&self, out: &mut W, mut fill: F)
    where
        W: write::RqWrite,
        F: FnMut(&'static str, &mut W),
    {
        let s = self.tmpl;
        let mut last: u16 = 0;

        let mut idx = 0;
        while idx < self.matches_len as usize {
            let m = &self.matches[idx];
            if last < m.start {
                out.write_str(&s[last as usize..m.start as usize]);
            }

            fill(&s[(m.start + 1) as usize..(m.end - 1) as usize], out);

            last = m.end;
            idx += 1;
        }

        if (last as usize) < s.len() {
            out.write_str(&s[last as usize..]);
        }
    }
}

// FIXME(awolverp): Use `std::str::pattern::Pattern` when it's stable
/// A search needle that can be located inside a UTF-8 haystack.
pub trait ReplacePattern: Copy {
    /// First match of this pattern in `haystack`.
    ///
    /// Returns `(byte_offset, match_len_in_bytes)`.
    fn find(self, haystack: &str) -> Option<(usize, usize)>;

    /// If this pattern is exactly one ASCII byte, return that byte.
    ///
    /// Used to prove that match boundaries are UTF-8 char boundaries without
    /// inspecting the haystack.
    fn as_ascii_byte(self) -> Option<u8> {
        None
    }
}

impl ReplacePattern for char {
    #[inline]
    fn find(self, haystack: &str) -> Option<(usize, usize)> {
        haystack.find(self).map(|i| (i, self.len_utf8()))
    }

    #[inline]
    fn as_ascii_byte(self) -> Option<u8> {
        self.is_ascii().then_some(self as u8)
    }
}

impl ReplacePattern for &str {
    #[inline]
    fn find(self, haystack: &str) -> Option<(usize, usize)> {
        // An empty needle matches at every byte offset and would loop forever
        // (or insert between every character). Treat it as "no match".
        if self.is_empty() {
            return None;
        }
        haystack.find(self).map(|i| (i, self.len()))
    }

    #[inline]
    fn as_ascii_byte(self) -> Option<u8> {
        let bytes = self.as_bytes();
        match bytes {
            [b] if b.is_ascii() => Some(*b),
            _ => None,
        }
    }
}

/// Replace every occurrence of `from` with `to`, writing the result to `out`.
///
/// Matches are non-overlapping and searched left to right, same as [`str::replace`].
/// Empty `&str` needles are ignored (no infinite loop, input is copied as-is).
#[inline]
pub fn replace_to<P, W>(haystack: &str, from: P, to: &str, out: &mut W)
where
    P: ReplacePattern,
    W: write::RqWrite,
{
    // Single ASCII byte → single ASCII byte: still go through the generic loop.
    // `str::find(char)` already uses memchr, which beats a hand-rolled byte scan
    // when matches are sparse, and the generic loop is correct for every other case.

    let mut last_end = 0;
    let mut search_at = 0;

    while let Some((rel, len)) = from.find(&haystack[search_at..]) {
        let start = search_at + rel;
        out.write_str(&haystack[last_end..start]);
        out.write_str(to);
        last_end = start + len;
        search_at = last_end;

        // Defensive: a zero-width match would otherwise spin.
        if len == 0 {
            break;
        }
    }

    out.write_str(&haystack[last_end..]);
}
