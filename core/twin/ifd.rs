//! Image file directories: the header of a TIFF file, its chain of directories, and those that an entry
//! points to.


use crate::number::{long, word};

/// Which directory an entry is in, which says what its tag means.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Tiff,
    Exif,
    Gps,
    Interop,
}

/// An entry of a directory, and where its value is in the file.
#[derive(Debug, Clone, Copy)]
pub struct Entry {
    pub place: Place,
    /// The number of the directory in the chain, from 0 on.
    pub number: u16,
    pub tag: u16,
    pub kind: u16,
    pub count: u32,
    /// Where the value starts, or for an unknown kind, where the value or its offset stands.
    pub offset: usize,
}

/// Why a file is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    TruncatedHeader,
    ByteOrder,
    FortyTwo,
    TooMany,
    TruncatedCount,
    Visited,
    TruncatedDirectory,
    TruncatedNext,
    TruncatedValue,
    Pointer,
    NextOfInner,
}

/// What a TIFF file's directories say.
#[derive(Debug, Clone)]
pub struct Parsed {
    pub little: bool,
    pub entries: Vec<Entry>,
}

/// The bytes that one element of a kind takes, or 0 for an unknown kind.
pub fn unit(kind: u16) -> usize
{
    match kind {
        1 | 2 | 6 | 7 => 1,
        3 | 8 => 2,
        4 | 9 | 11 => 4,
        5 | 10 | 12 => 8,
        _ => 0,
    }
}

/// The directory that an entry points to, if it is for that.
fn inner(place: Place, tag: u16) -> Option<Place>
{
    match place {
        Place::Tiff => {
            if tag == 34665 {
                return Some(Place::Exif);
            }
            if tag == 34853 {
                return Some(Place::Gps);
            }
            None
        }
        Place::Exif => {
            if tag == 40965 {
                return Some(Place::Interop);
            }
            None
        }
        _ => None,
    }
}

/// Where the value of the entry at `at` is, or None if it reaches beyond the data.
fn value_of(bytes: &[u8], at: usize, little: bool) -> Option<usize>
{
    let size = unit(word(bytes, at + 2, little)) as u64 * long(bytes, at + 4, little) as u64;
    if size <= 4 {
        return Some(at + 8);
    }
    let offset = long(bytes, at + 8, little) as usize;
    if offset as u64 + size > bytes.len() as u64 {
        return None;
    }
    Some(offset)
}

/// The offset in the value of an entry that points to a directory: its first number.
fn pointer(bytes: &[u8], kind: u16, count: u32, offset: usize, little: bool) -> Option<usize>
{
    if count == 0 {
        return None;
    }
    match kind {
        1 => Some(bytes[offset] as usize),
        3 => Some(word(bytes, offset, little) as usize),
        4 => Some(long(bytes, offset, little) as usize),
        _ => None,
    }
}

/// The directories that were read, by where they start. The list is for the few of an honest file. A file
/// that has more gets a mark for each of its bytes, so that looking one up takes no longer.
struct Seen {
    few: Vec<usize>,
    marks: Vec<bool>,
}

const MOST: usize = 32;

/// Adds `at`, and says whether it was missing. `len` is the length of the data.
fn add(seen: &mut Seen, at: usize, len: usize) -> bool
{
    if seen.marks.len() > 0 {
        if at >= seen.marks.len() {
            return true;
        }
        let missing = !seen.marks[at];
        seen.marks[at] = true;
        return missing;
    }
    let mut missing = true;
    let mut i = 0;
    while i < seen.few.len() {
        if seen.few[i] == at {
            missing = false;
        }
        i += 1;
    }
    seen.few.push(at);
    if seen.few.len() > MOST {
        seen.marks = marked(&seen.few, len);
    }
    missing
}

/// A mark for each place below `len` that `few` has.
fn marked(few: &[usize], len: usize) -> Vec<bool>
{
    let mut marks = Vec::with_capacity(len);
    while marks.len() < len {
        marks.push(false);
    }
    let mut i = 0;
    while i < few.len() {
        let at = few[i];
        if at < marks.len() {
            marks[at] = true;
        }
        i += 1;
    }
    marks
}

#[inline]
fn min(one: usize, two: usize) -> usize {
    if one < two { one } else { two }
}

/// Reads the directory at `offset` and those that it points to. Gives the offset of the one that follows.
/// `depth` is how deep directories may still nest.
fn read(
    bytes: &[u8],
    little: bool,
    depth: u8,
    place: Place,
    number: u16,
    offset: usize,
    entries: &mut Vec<Entry>,
    seen: &mut Seen,
) -> Result<usize, Fault>
{
    if depth == 0 || bytes.len() < 2 || offset > bytes.len() - 2 {
        return Err(Fault::TruncatedCount);
    }
    let count = word(bytes, offset, little) as usize;
    if !add(seen, offset, bytes.len()) {
        return Err(Fault::Visited);
    }
    // As many as the data has room for.
    entries.reserve(min(count, bytes.len() / 12));
    let mut i = 0;
    while i < count {
        let at = offset + 2 + 12 * i;
        if bytes.len() - at < 12 {
            return Err(Fault::TruncatedDirectory);
        }
        let tag = word(bytes, at, little);
        let kind = word(bytes, at + 2, little);
        let count = long(bytes, at + 4, little);
        let Some(value) = value_of(bytes, at, little) else {
            return Err(Fault::TruncatedValue);
        };
        match inner(place, tag) {
            None => entries.push(Entry { place, number, tag, kind, count, offset: value }),
            Some(inner) => {
                let Some(target) = pointer(bytes, kind, count, value, little) else {
                    return Err(Fault::Pointer);
                };
                let next = read(bytes, little, depth - 1, inner, number, target, entries, seen)?;
                if next != 0 {
                    return Err(Fault::NextOfInner);
                }
            }
        }
        i += 1;
    }
    let end = offset + 2 + 12 * count;
    if bytes.len() - end < 4 {
        return Err(Fault::TruncatedNext);
    }
    Ok(long(bytes, end, little) as usize)
}

/// Reads a whole TIFF file. Any bytes will do.
pub fn parse(bytes: &[u8]) -> Result<Parsed, Fault>
{
    if bytes.len() < 8 {
        return Err(Fault::TruncatedHeader);
    }
    let little = if bytes[0] == 73 && bytes[1] == 73 {
        true
    } else if bytes[0] == 77 && bytes[1] == 77 {
        false
    } else {
        return Err(Fault::ByteOrder);
    };
    if word(bytes, 2, little) != 42 {
        return Err(Fault::FortyTwo);
    }
    let mut offset = long(bytes, 4, little) as usize;
    let mut entries = Vec::new();
    let mut seen = Seen { few: Vec::new(), marks: Vec::new() };
    let mut number = 0;
    while offset != 0 {
        if number >= 8 {
            return Err(Fault::TooMany);
        }
        offset = read(bytes, little, 3, Place::Tiff, number, offset, &mut entries, &mut seen)?;
        number += 1;
    }
    Ok(Parsed { little, entries })
}
