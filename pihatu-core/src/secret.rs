use zeroize::{Zeroize, ZeroizeOnDrop};

/// Fixed-capacity byte buffer that never leaves typed text behind.
///
/// Invariant: every byte at or beyond `len` is zero. Each operation that shortens the
/// buffer erases what it removes, so there is never a stale tail to clean up later.
pub(crate) struct SecretBuf<const N: usize> {
    bytes: [u8; N],
    len: usize,
}

impl<const N: usize> SecretBuf<N> {
    pub(crate) const fn new() -> Self {
        Self {
            bytes: [0; N],
            len: 0,
        }
    }

    pub(crate) fn as_bytes(&self) -> &[u8] {
        &self.bytes[..self.len]
    }

    /// The contents as text. Only `push` and `push_char` add data, and callers of the
    /// former add ASCII, so the fallback is unreachable; it is there because an IME
    /// must not panic inside somebody else's process.
    pub(crate) fn as_str(&self) -> &str {
        core::str::from_utf8(self.as_bytes()).unwrap_or_default()
    }

    pub(crate) const fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub(crate) const fn is_full(&self) -> bool {
        self.len == N
    }

    pub(crate) fn push(&mut self, byte: u8) {
        debug_assert!(!self.is_full());
        if let Some(slot) = self.bytes.get_mut(self.len) {
            *slot = byte;
            self.len += 1;
        }
    }

    pub(crate) fn push_char(&mut self, c: char) {
        let end = self.len + c.len_utf8();
        debug_assert!(end <= N);
        if let Some(slot) = self.bytes.get_mut(self.len..end) {
            c.encode_utf8(slot);
            self.len = end;
        }
    }

    pub(crate) fn pop(&mut self) {
        if let Some(last) = self.len.checked_sub(1) {
            self.bytes[last].zeroize();
            self.len = last;
        }
    }

    /// Removes the first `count` bytes.
    pub(crate) fn drop_front(&mut self, count: usize) {
        let count = count.min(self.len);
        self.bytes.copy_within(count..self.len, 0);
        self.bytes[self.len - count..self.len].zeroize();
        self.len -= count;
    }
}

impl<const N: usize> Zeroize for SecretBuf<N> {
    fn zeroize(&mut self) {
        self.bytes[..self.len].zeroize();
        self.len = 0;
    }
}

impl<const N: usize> Drop for SecretBuf<N> {
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl<const N: usize> ZeroizeOnDrop for SecretBuf<N> {}

#[cfg(test)]
impl<const N: usize> SecretBuf<N> {
    /// Whether the entire backing array, not just the live part, is zero.
    pub(crate) fn is_erased(&self) -> bool {
        self.bytes.iter().all(|&b| b == 0)
    }

    pub(crate) fn tail_is_erased(&self) -> bool {
        self.bytes[self.len..].iter().all(|&b| b == 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::ManuallyDrop;

    fn filled() -> SecretBuf<8> {
        let mut buf = SecretBuf::new();
        b"secret".iter().for_each(|&b| buf.push(b));
        buf
    }

    #[test]
    fn shortening_erases_what_it_removes() {
        let mut buf = filled();
        buf.pop();
        assert_eq!(buf.as_bytes(), b"secre");
        assert!(buf.tail_is_erased());

        buf.drop_front(3);
        assert_eq!(buf.as_bytes(), b"re");
        assert!(buf.tail_is_erased());

        buf.zeroize();
        assert!(buf.is_empty() && buf.is_erased());
    }

    #[test]
    fn dropping_erases_the_storage() {
        let mut buf = ManuallyDrop::new(filled());
        let bytes = &raw const buf.bytes;
        // SAFETY: `buf` is dropped exactly once, here. `ManuallyDrop` keeps its storage
        // alive, and a `[u8; 8]` is valid to read whatever `drop` left in it.
        let after = unsafe {
            ManuallyDrop::drop(&mut buf);
            bytes.read()
        };
        assert_eq!(after, [0; 8]);
    }

    #[test]
    fn popping_an_empty_buffer_is_harmless() {
        let mut buf = SecretBuf::<4>::new();
        buf.pop();
        buf.drop_front(9);
        assert!(buf.is_empty());
    }
}
