//! rattle_exif against kamadak-exif 0.6.2, over TIFF data built here in every container it reads.

use std::io::{BufReader, Cursor};

use oracle_exif::{Random, mutate};

/// Everything a caller can learn from a file, as text. The two crates have the same names, so one
/// macro writes both readers.
macro_rules! describe {
    ($name:ident, $exif:ident) => {
        fn $name(bytes: &[u8], buffer: usize) -> Result<String, String> {
            use std::fmt::Write;
            let mut reader = BufReader::with_capacity(buffer, Cursor::new(bytes));
            let exif = $exif::Reader::new()
                .read_from_container(&mut reader)
                .map_err(|e| format!("{e:?} / {e}"))?;
            let mut out = format!("little endian {}\n", exif.little_endian());
            for tag in [
                $exif::Tag::DateTimeOriginal,
                $exif::Tag::DateTime,
                $exif::Tag::PixelXDimension,
                $exif::Tag::PixelYDimension,
            ] {
                let field = exif.get_field(tag, $exif::In::PRIMARY);
                let uint = field.and_then(|f| f.value.get_uint(0));
                writeln!(out, "{tag}: {:?} {uint:?}", field.map(|f| &f.value)).unwrap();
            }
            for f in exif.fields() {
                write!(out, "{} {:?} {} {:?} ", f.tag, f.tag, f.ifd_num, f.value).unwrap();
                write!(out, "{} | ", f.display_value()).unwrap();
                writeln!(out, "{}", f.display_value().with_unit(&exif)).unwrap();
                writeln!(out, "{:?} {:?}", f.tag.description(), f.tag.default_value()).unwrap();
            }
            Ok(out)
        }
    };
}
describe!(ours, rattle_exif);
describe!(theirs, exif);

struct Tiff<'a> {
    random: &'a mut Random,
    little: bool,
    out: Vec<u8>,
}

impl Tiff<'_> {
    fn u16(&self, value: u16) -> [u8; 2] {
        if self.little { value.to_le_bytes() } else { value.to_be_bytes() }
    }

    fn u32(&self, value: u32) -> [u8; 4] {
        if self.little { value.to_le_bytes() } else { value.to_be_bytes() }
    }

    fn date(&mut self) -> Vec<u8> {
        let r = &mut *self.random;
        let mut text = match r.below(8) {
            0 => b"    :  :     :  :  ".to_vec(),
            1 => b"2021-03-04T05:06:07".to_vec(),
            2 => b"2021:03:04".to_vec(),
            _ => format!(
                "{:04}:{:02}:{:02} {:02}:{:02}:{:02}",
                r.below(3000), r.below(14), r.below(33), r.below(25), r.below(61), r.below(61)
            )
            .into_bytes(),
        };
        if !self.random.chance(6) {
            text.push(0);
        }
        text
    }

    /// Writes the values and then the IFD that points at them; returns the IFD's offset.
    fn ifd(&mut self, context: usize, next: u32, children: &[(u16, u32)]) -> u32 {
        const TAGS: [&[u16]; 4] = [
            &[
                0x100, 0x101, 0x102, 0x103, 0x106, 0x10e, 0x10f, 0x110, 0x112, 0x115, 0x11a, 0x11b,
                0x11c, 0x128, 0x131, 0x132, 0x13b, 0x13e, 0x213, 0x8298,
            ],
            &[
                0x829a, 0x829d, 0x8822, 0x8827, 0x8830, 0x9000, 0x9003, 0x9004, 0x9010, 0x9101,
                0x9102, 0x9201, 0x9202, 0x9204, 0x9205, 0x9206, 0x9207, 0x9208, 0x9209, 0x920a,
                0x9214, 0x927c, 0x9286, 0x9290, 0xa000, 0xa001, 0xa002, 0xa003, 0xa20e, 0xa210,
                0xa217, 0xa300, 0xa301, 0xa302, 0xa401, 0xa402, 0xa403, 0xa404, 0xa405, 0xa406,
                0xa407, 0xa408, 0xa409, 0xa40a, 0xa40c, 0xa420, 0xa432, 0xa433, 0xa434, 0xa460,
                0xa461,
            ],
            &[
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0xa, 0xb, 0xc, 0xd, 0xe, 0xf, 0x10, 0x11, 0x12, 0x13,
                0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f,
            ],
            &[1, 2, 0x1000, 0x1001, 0x1002],
        ];
        const SIZES: [usize; 14] = [0, 1, 1, 2, 4, 8, 1, 1, 2, 4, 8, 4, 8, 0];
        let mut entries = Vec::new();
        for _ in 0..self.random.below(12) {
            let tag = if self.random.chance(12) {
                self.random.next() as u16
            } else {
                TAGS[context][self.random.below(TAGS[context].len() as u64) as usize]
            };
            // Mostly the types that real files have.
            let kind = if self.random.chance(3) {
                self.random.below(14) as u16
            } else {
                [2, 3, 4, 5, 7][self.random.below(5) as usize]
            };
            let is_date = matches!((context, tag), (0, 0x132) | (1, 0x9003) | (1, 0x9004));
            let is_size = context == 1 && matches!(tag, 0xa002 | 0xa003);
            let (kind, count, data) = if is_date && !self.random.chance(8) {
                let data = self.date();
                (2, data.len() as u32, data)
            } else {
                let kind = if is_size && !self.random.chance(8) {
                    [1, 3, 4][self.random.below(3) as usize]
                } else {
                    kind
                };
                let count = self.random.below(6) as u32;
                let mut data = Vec::new();
                for _ in 0..count as usize * SIZES[kind as usize] {
                    // Small numbers reach the named values; text reaches the ASCII ones.
                    data.push(match (kind, self.random.below(4)) {
                        (2, 0) => 0,
                        (2 | 7, _) => 0x20 + self.random.below(96) as u8,
                        (_, 0) => self.random.next() as u8,
                        (_, 1) => self.random.below(10) as u8,
                        _ => 0,
                    });
                }
                (kind, count, data)
            };
            entries.push((tag, kind, count, data));
        }
        let mut raw = Vec::new();
        for (tag, kind, count, data) in entries {
            let mut field = data.clone();
            if data.len() > 4 {
                field = self.u32(self.out.len() as u32).to_vec();
                self.out.extend_from_slice(&data);
            }
            field.resize(4, 0);
            raw.push((tag, kind, count, field));
        }
        for (tag, offset) in children {
            let at = self.random.below(raw.len() as u64 + 1) as usize;
            raw.insert(at, (*tag, 4, 1, self.u32(*offset).to_vec()));
        }
        let start = self.out.len() as u32;
        let count = self.u16(raw.len() as u16);
        self.out.extend_from_slice(&count);
        for (tag, kind, count, field) in raw {
            let (tag, kind, count) = (self.u16(tag), self.u16(kind), self.u32(count));
            self.out.extend_from_slice(&tag);
            self.out.extend_from_slice(&kind);
            self.out.extend_from_slice(&count);
            self.out.extend_from_slice(&field);
        }
        let next = self.u32(next);
        self.out.extend_from_slice(&next);
        start
    }
}

fn tiff(random: &mut Random) -> Vec<u8> {
    let little = random.chance(2);
    let head: &[u8] = if little { b"II\x2a\0" } else { b"MM\0\x2a" };
    let mut t = Tiff { random, little, out: head.to_vec() };
    t.out.extend_from_slice(&[0; 4]);
    let mut children = Vec::new();
    if !t.random.chance(6) {
        let interop = match t.random.chance(2) {
            true => vec![(0xa005, t.ifd(3, 0, &[]))],
            false => vec![],
        };
        children.push((0x8769, t.ifd(1, 0, &interop)));
    }
    if t.random.chance(2) {
        children.push((0x8825, t.ifd(2, 0, &[])));
    }
    let thumbnail = if t.random.chance(3) { t.ifd(0, 0, &[]) } else { 0 };
    let first = t.ifd(0, thumbnail, &children);
    let first = t.u32(first);
    t.out[4..8].copy_from_slice(&first);
    t.out
}

fn boxed(kind: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let mut out = (body.len() as u32 + 8).to_be_bytes().to_vec();
    out.extend_from_slice(kind);
    out.extend_from_slice(body);
    out
}

fn contained(random: &mut Random, tiff: &[u8]) -> (&'static str, Vec<u8>) {
    let len = tiff.len();
    match random.below(5) {
        0 => ("TIFF", tiff.to_vec()),
        1 => {
            let mut out = b"\xff\xd8".to_vec();
            if random.chance(2) {
                out.extend_from_slice(b"\xff\xe0\x00\x10JFIF\0\x01\x01\0\0\x01\0\x01\0\0");
            }
            out.extend_from_slice(b"\xff\xe1");
            out.extend_from_slice(&(len as u16 + 8).to_be_bytes());
            out.extend_from_slice(b"Exif\0\0");
            out.extend_from_slice(tiff);
            out.extend_from_slice(b"\xff\xd9");
            ("JPEG", out)
        }
        2 => {
            let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
            // Long enough at times to go past the first 4096 bytes.
            let skipped = random.below(9000) as usize;
            out.extend_from_slice(&(skipped as u32).to_be_bytes());
            out.extend_from_slice(b"tEXt");
            out.resize(out.len() + skipped + 4, 7);
            out.extend_from_slice(&(len as u32).to_be_bytes());
            out.extend_from_slice(b"eXIf");
            out.extend_from_slice(tiff);
            out.extend_from_slice(b"CRC_");
            ("PNG", out)
        }
        3 => {
            let mut body = b"WEBP".to_vec();
            if random.chance(2) {
                body.extend_from_slice(b"VP8 \x03\0\0\0abc\0");
            }
            body.extend_from_slice(b"EXIF");
            body.extend_from_slice(&(len as u32).to_le_bytes());
            body.extend_from_slice(tiff);
            if len % 2 == 1 {
                body.push(0);
            }
            let mut out = b"RIFF".to_vec();
            out.extend_from_slice(&(body.len() as u32).to_le_bytes());
            out.extend_from_slice(&body);
            ("WebP", out)
        }
        _ => {
            let mut item = 6u32.to_be_bytes().to_vec();
            item.extend_from_slice(b"Exif\0\0");
            item.extend_from_slice(tiff);
            let infe = boxed(b"infe", b"\x02\0\0\0\x1e\x1d\0\0Exif\0");
            let mut iinf = b"\0\0\0\0\0\x01".to_vec();
            iinf.extend_from_slice(&infe);
            let iinf = boxed(b"iinf", &iinf);
            let in_idat = random.chance(2);
            // Version 1, 4-byte offsets and lengths; one item with one extent.
            let iloc = |offset: u32| {
                let mut body = b"\x01\0\0\0\x44\0\0\x01\x1e\x1d\0".to_vec();
                body.push(u8::from(in_idat));
                body.extend_from_slice(b"\0\0\0\x01");
                body.extend_from_slice(&offset.to_be_bytes());
                body.extend_from_slice(&(item.len() as u32).to_be_bytes());
                boxed(b"iloc", &body)
            };
            let ftyp = boxed(b"ftyp", b"heic\0\0\0\0mif1heic");
            let build = |offset: u32| {
                let mut meta = vec![0; 4];
                meta.extend_from_slice(&iloc(offset));
                meta.extend_from_slice(&iinf);
                if in_idat {
                    meta.extend_from_slice(&boxed(b"idat", &item));
                }
                let mut out = ftyp.clone();
                out.extend_from_slice(&boxed(b"meta", &meta));
                out
            };
            if in_idat {
                return ("HEIF in idat", build(0));
            }
            let mut out = build(build(0).len() as u32 + 8);
            out.extend_from_slice(&boxed(b"mdat", &item));
            ("HEIF in mdat", out)
        }
    }
}

#[test]
fn every_container_whole_and_damaged() {
    let seed = 21;
    let mut random = Random::new(seed);
    let mut counts = std::collections::BTreeMap::new();
    for case in 0..60_000 {
        let tiff = tiff(&mut random);
        let (name, whole) = contained(&mut random, &tiff);
        for round in 0..4 {
            let bytes = if round == 0 { whole.clone() } else { mutate(&mut random, &whole) };
            let buffer = [16, 512, 8192][random.below(3) as usize];
            let (a, b) = (ours(&bytes, buffer), theirs(&bytes, buffer));
            assert_eq!(a, b, "case {case}, round {round}, {name}: {bytes:02x?}");
            let kind = if round == 0 { "whole" } else { "damaged" };
            let count: &mut (u32, u32) = counts.entry((name, kind)).or_default();
            count.0 += 1;
            count.1 += u32::from(a.is_ok());
        }
    }
    for ((name, kind), (compared, accepted)) in counts {
        println!("{name}, {kind}: seed {seed}, {compared} compared, {accepted} accepted");
    }
}

/// A TIFF file of directories whose offsets often loop, overlap or lie outside.
fn tangled(random: &mut Random) -> Vec<u8> {
    let little = random.chance(2);
    let head: &[u8] = if little { b"II\x2a\0" } else { b"MM\0\x2a" };
    let mut t = Tiff { random, little, out: head.to_vec() };
    // Mostly a few directories, and at times more than a list of them is kept for.
    let directories = match t.random.below(8) {
        0 => 30 + t.random.below(60),
        _ => 1 + t.random.below(6),
    };
    const SIZE: u64 = 2 + 4 * 12 + 4;
    let place = |random: &mut Random| match random.below(12) {
        0 => random.below(8 + directories * SIZE + 20) as u32,
        1 => random.next() as u32,
        2 => 0,
        _ => (8 + random.below(directories) * SIZE) as u32,
    };
    let first = if t.random.chance(8) { place(t.random) } else { 8 };
    let first = t.u32(first);
    t.out.extend_from_slice(&first);
    for index in 0..directories {
        let many = directories > 6 && index == 0;
        let count = if many { directories as u16 + 1 } else { t.random.below(5) as u16 };
        let bytes = t.u16(count);
        t.out.extend_from_slice(&bytes);
        for i in 0..count {
            let tag = [0x8769, 0x8825, 0xa005, 0x0100, 0x9003][t.random.below(5) as usize];
            let tag = if many { 0x8769 } else { tag };
            let kind = if t.random.chance(6) { t.random.below(14) as u16 } else { 4 };
            let count = if t.random.chance(6) { t.random.below(4) as u32 } else { 1 };
            let to = if many && !t.random.chance(200) {
                // Small directories without entries, after all others.
                (8 + directories * SIZE + 12 * (directories + 1) + 6 * u64::from(i)) as u32
            } else {
                place(t.random)
            };
            for bytes in [t.u16(tag).to_vec(), t.u16(kind).to_vec(), t.u32(count).to_vec(), t.u32(to).to_vec()] {
                t.out.extend_from_slice(&bytes);
            }
        }
        let next = if t.random.chance(3) { place(t.random) } else { 0 };
        let next = t.u32(next);
        t.out.extend_from_slice(&next);
        let end = 8 + (index + 1) * SIZE + if directories > 6 { 12 * (directories + 1) } else { 0 };
        if t.out.len() < end as usize {
            t.out.resize(end as usize, 0);
        }
    }
    let spare = t.random.below(700) as usize;
    t.out.resize(t.out.len() + spare, 0);
    t.out
}

#[test]
fn offsets_that_loop_or_lie_outside() {
    let seed = 1221;
    let mut random = Random::new(seed);
    let mut outcomes = std::collections::BTreeMap::new();
    for case in 0..400_000 {
        let bytes = tangled(&mut random);
        let (a, b) = (ours(&bytes, 8192), theirs(&bytes, 8192));
        assert_eq!(a, b, "case {case}: {bytes:02x?}");
        let outcome = match a {
            Ok(_) => "accepted".to_string(),
            Err(why) => why,
        };
        *outcomes.entry(outcome).or_insert(0u32) += 1;
    }
    for (outcome, count) in &outcomes {
        println!("seed {seed}, {count}: {outcome}");
    }
    // Each has to occur, or this test compares less than it says.
    for why in ["accepted", "Already visited", "Truncated IFD count", "Unexpected next", "Invalid pointer", "Truncated field value"] {
        assert!(outcomes.iter().any(|(o, n)| o.contains(why) && *n > 50), "{why}: {outcomes:?}");
    }
}
