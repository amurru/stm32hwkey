//! Minimal CBOR encoder.
//!
//! This is deliberately small: it only writes the subset of CBOR that the
//! `authenticatorGetInfo` response needs. A full decoder will be needed before
//! `makeCredential` and `getAssertion`, which have to parse host input. Keeping
//! the encoder explicit makes the wire format easy to inspect while learning.

/// Writes CBOR items into a fixed buffer.
///
/// Every method records an error instead of panicking when the buffer is full.
/// Call [`Encoder::finish`] to get the length, or `None` if anything overflowed.
pub struct Encoder<'a> {
    buf: &'a mut [u8],
    pos: usize,
    ok: bool,
}

impl<'a> Encoder<'a> {
    pub fn new(buf: &'a mut [u8]) -> Self {
        Self {
            buf,
            pos: 0,
            ok: true,
        }
    }

    /// Returns the encoded length, or `None` if the buffer was too small.
    pub fn finish(self) -> Option<usize> {
        if self.ok {
            Some(self.pos)
        } else {
            None
        }
    }

    fn put(&mut self, byte: u8) {
        if self.pos < self.buf.len() {
            self.buf[self.pos] = byte;
            self.pos += 1;
        } else {
            self.ok = false;
        }
    }

    fn put_slice(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.put(byte);
        }
    }

    /// Writes a CBOR head: the major type plus the shortest argument form.
    fn head(&mut self, major: u8, value: u64) {
        let base = major << 5;
        if value < 24 {
            self.put(base | value as u8);
        } else if value <= u8::MAX as u64 {
            self.put(base | 24);
            self.put(value as u8);
        } else if value <= u16::MAX as u64 {
            self.put(base | 25);
            self.put_slice(&(value as u16).to_be_bytes());
        } else if value <= u32::MAX as u64 {
            self.put(base | 26);
            self.put_slice(&(value as u32).to_be_bytes());
        } else {
            self.put(base | 27);
            self.put_slice(&value.to_be_bytes());
        }
    }

    /// Starts a map with `len` key/value pairs.
    pub fn map(&mut self, len: u64) {
        self.head(5, len);
    }

    /// Starts an array with `len` items.
    pub fn array(&mut self, len: u64) {
        self.head(4, len);
    }

    /// Writes an unsigned integer.
    pub fn uint(&mut self, value: u64) {
        self.head(0, value);
    }

    /// Writes a signed integer.
    pub fn int(&mut self, value: i64) {
        if value >= 0 {
            self.uint(value as u64);
        } else {
            self.head(1, (-1 - value) as u64);
        }
    }

    /// Writes a byte string.
    pub fn bytes(&mut self, value: &[u8]) {
        self.head(2, value.len() as u64);
        self.put_slice(value);
    }

    /// Writes a text string.
    pub fn text(&mut self, value: &str) {
        self.head(3, value.len() as u64);
        self.put_slice(value.as_bytes());
    }

    /// Writes a boolean.
    pub fn bool(&mut self, value: bool) {
        self.put(if value { 0xf5 } else { 0xf4 });
    }
}
