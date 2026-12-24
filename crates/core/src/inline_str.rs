//! Fixed-capacity, stack-allocated UTF-8 string for zero-allocation hot paths.

use core::fmt;
use core::ops::Deref;

/// Maximum UTF-8 byte capacity of [`InlineString`].
/// 64 Vietnamese chars * up to 4 bytes/char = 256 bytes.
pub const INLINE_STR_CAP: usize = 256;

/// A small UTF-8 string stored inline on the stack with zero heap allocation
/// and zero panics on overflow.
#[derive(Clone, Copy, Eq)]
pub struct InlineString {
    buf: [u8; INLINE_STR_CAP],
    len: usize,
}

impl InlineString {
    /// Creates an empty [`InlineString`].
    #[inline]
    pub const fn new() -> Self {
        Self {
            buf: [0u8; INLINE_STR_CAP],
            len: 0,
        }
    }

    /// Returns the string slice view.
    #[inline]
    pub fn as_str(&self) -> &str {
        // SAFETY: Only valid UTF-8 bytes are ever written via `push` / `push_str`,
        // and `self.len` is always maintained on a UTF-8 character boundary <= INLINE_STR_CAP.
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or_default()
    }

    /// Returns `true` if the string has length zero.
    #[inline]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns the byte length of the string.
    #[inline]
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Clears the string without touching capacity.
    #[inline]
    pub fn clear(&mut self) {
        self.len = 0;
    }

    /// Appends a single Unicode scalar value. Returns `false` if capacity would be exceeded.
    #[inline]
    pub fn push(&mut self, ch: char) -> bool {
        let mut encoded = [0u8; 4];
        let bytes = ch.encode_utf8(&mut encoded).as_bytes();
        if self.len + bytes.len() > INLINE_STR_CAP {
            return false;
        }
        self.buf[self.len..self.len + bytes.len()].copy_from_slice(bytes);
        self.len += bytes.len();
        true
    }

    /// Appends a string slice. Returns `false` if capacity would be exceeded.
    #[inline]
    pub fn push_str(&mut self, s: &str) -> bool {
        let bytes = s.as_bytes();
        if self.len + bytes.len() > INLINE_STR_CAP {
            return false;
        }
        self.buf[self.len..self.len + bytes.len()].copy_from_slice(bytes);
        self.len += bytes.len();
        true
    }
}

impl Default for InlineString {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl Deref for InlineString {
    type Target = str;

    #[inline]
    fn deref(&self) -> &Self::Target {
        self.as_str()
    }
}

impl AsRef<str> for InlineString {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl PartialEq for InlineString {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}

impl PartialEq<str> for InlineString {
    #[inline]
    fn eq(&self, other: &str) -> bool {
        self.as_str() == other
    }
}

impl PartialEq<&str> for InlineString {
    #[inline]
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}

impl fmt::Debug for InlineString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_str(), f)
    }
}

impl fmt::Display for InlineString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.as_str(), f)
    }
}
