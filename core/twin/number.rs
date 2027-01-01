//! Numbers and texts in a file's bytes.

/// The 16-bit number at `at`, or 0 if the data ends before that.
#[inline]
pub fn word(bytes: &[u8], at: usize, little: bool) -> u16
{
    if bytes.len() < 2 || at > bytes.len() - 2 {
        return 0;
    }
    let first = bytes[at] as u16;
    let second = bytes[at + 1] as u16;
    if little { first + second * 256 } else { first * 256 + second }
}

/// The 32-bit number at `at`, or 0 if the data ends before that.
#[inline]
pub fn long(bytes: &[u8], at: usize, little: bool) -> u32
{
    if bytes.len() < 4 || at > bytes.len() - 4 {
        return 0;
    }
    let first = word(bytes, at, little) as u32;
    let second = word(bytes, at + 2, little) as u32;
    if little { first + second * 65536 } else { first * 65536 + second }
}

/// The 64-bit number at `at`, or 0 if the data ends before that.
#[inline]
pub fn quad(bytes: &[u8], at: usize, little: bool) -> u64
{
    if bytes.len() < 8 || at > bytes.len() - 8 {
        return 0;
    }
    let first = long(bytes, at, little) as u64;
    let second = long(bytes, at + 4, little) as u64;
    if little { first + second * 4294967296 } else { first * 4294967296 + second }
}

/// `count` 16-bit numbers from `at` on, or none if the data ends before the last.
pub fn words(bytes: &[u8], at: usize, count: usize, little: bool) -> Vec<u16>
{
    if at > bytes.len() || count > (bytes.len() - at) / 2 {
        return Vec::new();
    }
    let mut all = Vec::with_capacity(count);
    let mut i = 0;
    while i < count {
        all.push(word(bytes, at + 2 * i, little));
        i += 1;
    }
    all
}

/// `count` 32-bit numbers from `at` on, or none if the data ends before the last.
pub fn longs(bytes: &[u8], at: usize, count: usize, little: bool) -> Vec<u32>
{
    if at > bytes.len() || count > (bytes.len() - at) / 4 {
        return Vec::new();
    }
    let mut all = Vec::with_capacity(count);
    let mut i = 0;
    while i < count {
        all.push(long(bytes, at + 4 * i, little));
        i += 1;
    }
    all
}

/// `count` 64-bit numbers from `at` on, or none if the data ends before the last.
pub fn quads(bytes: &[u8], at: usize, count: usize, little: bool) -> Vec<u64>
{
    if at > bytes.len() || count > (bytes.len() - at) / 8 {
        return Vec::new();
    }
    let mut all = Vec::with_capacity(count);
    let mut i = 0;
    while i < count {
        all.push(quad(bytes, at + 8 * i, little));
        i += 1;
    }
    all
}

/// `count` pairs of 32-bit numbers from `at` on, or none if the data ends before the last.
pub fn pairs(bytes: &[u8], at: usize, count: usize, little: bool) -> Vec<(u32, u32)>
{
    if at > bytes.len() || count > (bytes.len() - at) / 8 {
        return Vec::new();
    }
    let mut all = Vec::with_capacity(count);
    let mut i = 0;
    while i < count {
        let one = at + 8 * i;
        all.push((long(bytes, one, little), long(bytes, one + 4, little)));
        i += 1;
    }
    all
}

/// A copy of the bytes of `value` from `from` to `to`.
fn piece(value: &[u8], from: usize, to: usize) -> Vec<u8>
{
    let mut copy = Vec::with_capacity(to - from);
    copy.extend_from_slice(&value[from..to]);
    copy
}

/// The texts of an ASCII value. Each ends with a NUL, which the last may lack.
pub fn texts(value: &[u8]) -> Vec<Vec<u8>>
{
    let mut all = Vec::new();
    let mut from = 0;
    let mut i = 0;
    while i < value.len() {
        if value[i] == 0 {
            all.push(piece(value, from, i));
            from = i + 1;
        }
        i += 1;
    }
    if from < value.len() {
        all.push(piece(value, from, value.len()));
    }
    all
}
