//! Exif attributes read from small JPEG files, and from TIFF data with as many entries as a camera writes.

use std::io::Cursor;
use std::time::{Duration, Instant};

use rattle_exif::{In, Reader, Tag, Value};

use crate::tools::{Checksum, Random, report};

const FILES: usize = 10_000;
const CAMERAS: usize = 10_000;

fn entry(out: &mut Vec<u8>, tag: u16, kind: u16, count: u32, value: u32) {
    out.extend_from_slice(&tag.to_le_bytes());
    out.extend_from_slice(&kind.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&value.to_le_bytes());
}

/// A JPEG with a date in IFD0 and another beside the pixel dimensions in its Exif IFD.
fn jpeg(random: &mut Random) -> Vec<u8> {
    let mut tiff = b"II\x2a\0\x08\0\0\0\x02\0".to_vec();
    entry(&mut tiff, 0x0132, 2, 20, 80);
    entry(&mut tiff, 0x8769, 4, 1, 38);
    tiff.extend_from_slice(&[0u8; 4]);
    tiff.extend_from_slice(&[3u8, 0]);
    entry(&mut tiff, 0x9003, 2, 20, 100);
    entry(&mut tiff, 0xa002, 4, 1, random.below(9000) as u32);
    entry(&mut tiff, 0xa003, 4, 1, random.below(9000) as u32);
    tiff.extend_from_slice(&[0u8; 4]);
    for _ in 0..2 {
        let date = format!(
            "{:04}:{:02}:{:02} {:02}:{:02}:{:02}\0",
            1990 + random.below(40),
            1 + random.below(12),
            1 + random.below(28),
            random.below(24),
            random.below(60),
            random.below(60)
        );
        tiff.extend_from_slice(date.as_bytes());
    }
    let mut out = b"\xff\xd8\xff\xe1".to_vec();
    out.extend_from_slice(&(tiff.len() as u16 + 8).to_be_bytes());
    out.extend_from_slice(b"Exif\0\0");
    out.extend_from_slice(tiff.as_slice());
    out.extend_from_slice(b"\xff\xd9");
    out
}

/// A directory of TIFF data under construction: its entries, and what of their values is too long for them.
struct Directory {
    start: u32,
    entries: u32,
    table: Vec<u8>,
    values: Vec<u8>,
}

impl Directory {
    fn new(start: u32, entries: u32) -> Directory {
        Directory { start, entries, table: (entries as u16).to_le_bytes().to_vec(), values: Vec::new() }
    }

    fn value(&mut self, tag: u16, kind: u16, count: u32, bytes: &[u8]) {
        let mut small = [0u8; 4];
        let value = if bytes.len() <= 4 {
            small[..bytes.len()].copy_from_slice(bytes);
            u32::from_le_bytes(small)
        } else {
            let at = self.start + 2 + 12 * self.entries + 4 + self.values.len() as u32;
            self.values.extend_from_slice(bytes);
            at
        };
        entry(&mut self.table, tag, kind, count, value);
    }

    fn finish(mut self, out: &mut Vec<u8>) -> u32 {
        self.table.extend_from_slice(&[0u8; 4]);
        out.extend_from_slice(self.table.as_slice());
        out.extend_from_slice(self.values.as_slice());
        out.len() as u32
    }
}

/// TIFF data as a camera writes it: 12 entries, 32 more for Exif with a maker note of 8,000 bytes, and 8 for GPS.
fn camera(random: &mut Random) -> Vec<u8> {
    let mut out = b"II\x2a\0\x08\0\0\0".to_vec();
    let rational = |random: &mut Random, count: usize| {
        let mut bytes = Vec::new();
        for _ in 0..2 * count {
            bytes.extend_from_slice(&(1 + random.below(5000) as u32).to_le_bytes());
        }
        bytes
    };
    let text = |random: &mut Random| {
        let mut bytes = Vec::new();
        for _ in 0..8 + random.below(20) {
            bytes.push(b'a' + random.below(26) as u8);
        }
        bytes.push(0);
        bytes
    };
    let date = b"2026:12:31 23:59:58\0";

    // The pointers come last, once it is known where the directories are.
    let mut first = Directory::new(8, 12);
    for tag in [0x10e, 0x10f, 0x110, 0x131, 0x8298] {
        let bytes = text(random);
        first.value(tag, 2, bytes.len() as u32, bytes.as_slice());
    }
    first.value(0x112, 3, 1, &[1, 0]);
    first.value(0x11a, 5, 1, rational(random, 1).as_slice());
    first.value(0x11b, 5, 1, rational(random, 1).as_slice());
    first.value(0x128, 3, 1, &[2, 0]);
    first.value(0x132, 2, 20, date);
    let exif_at = 8 + 2 + 12 * 12 + 4 + first.values.len() as u32;
    first.value(0x8769, 4, 1, &exif_at.to_le_bytes());

    let mut exif = Directory::new(exif_at, 32);
    for tag in [0x829a, 0x829d, 0x9202, 0x9205, 0x920a, 0xa20e, 0xa20f, 0xa404] {
        exif.value(tag, 5, 1, rational(random, 1).as_slice());
    }
    for tag in [0x9201, 0x9203, 0x9204] {
        exif.value(tag, 10, 1, rational(random, 1).as_slice());
    }
    for tag in [0x8822, 0x8827, 0x9207, 0x9208, 0x9209, 0xa001, 0xa210, 0xa217, 0xa401, 0xa402, 0xa403, 0xa405, 0xa406] {
        exif.value(tag, 3, 1, &(random.below(4) as u16).to_le_bytes());
    }
    for tag in [0x9003, 0x9004] {
        exif.value(tag, 2, 20, date);
    }
    exif.value(0x9000, 7, 4, b"0232");
    exif.value(0xa002, 4, 1, &(random.below(9000) as u32).to_le_bytes());
    exif.value(0xa003, 4, 1, &(random.below(9000) as u32).to_le_bytes());
    exif.value(0xa432, 5, 4, rational(random, 4).as_slice());
    let mut note = Vec::new();
    for _ in 0..1000 {
        note.extend_from_slice(&random.next().to_le_bytes());
    }
    exif.value(0x927c, 7, 8000, note.as_slice());
    exif.value(0xa434, 2, 5, b"Lens\0");
    let gps_at = exif_at + 2 + 12 * 32 + 4 + exif.values.len() as u32;
    first.value(0x8825, 4, 1, &gps_at.to_le_bytes());

    let mut gps = Directory::new(gps_at, 8);
    gps.value(0, 1, 4, &[2, 3, 0, 0]);
    gps.value(1, 2, 2, b"N\0");
    gps.value(2, 5, 3, rational(random, 3).as_slice());
    gps.value(3, 2, 2, b"W\0");
    gps.value(4, 5, 3, rational(random, 3).as_slice());
    gps.value(5, 1, 1, &[0]);
    gps.value(6, 5, 1, rational(random, 1).as_slice());
    gps.value(7, 5, 3, rational(random, 3).as_slice());

    first.finish(&mut out);
    exif.finish(&mut out);
    gps.finish(&mut out);
    out
}

/// Reads every entry of such data and decodes its value.
fn all_fields() {
    let mut random = Random::new(3);
    let mut spent = Duration::ZERO;
    let mut read = Checksum::new();
    for _ in 0..CAMERAS {
        let data = camera(&mut random);
        let start = Instant::now();
        let exif = Reader::new().read_raw(data).expect("reads");
        for field in exif.fields() {
            read.add(u64::from(field.tag.number()));
            match &field.value {
                Value::Byte(v) => read.add(v.iter().map(|x| u64::from(*x)).sum()),
                Value::Ascii(v) => read.add(v.iter().map(|x| x.len() as u64).sum()),
                Value::Short(v) => read.add(v.iter().map(|x| u64::from(*x)).sum()),
                Value::Long(v) => read.add(v.iter().map(|x| u64::from(*x)).sum()),
                Value::Rational(v) => read.add(v.iter().map(|x| u64::from(x.num) + u64::from(x.denom)).sum()),
                Value::SRational(v) => read.add(v.iter().map(|x| x.num as u64 + x.denom as u64).sum()),
                Value::Undefined(v, at) => read.add(v.len() as u64 + u64::from(*at)),
                _ => read.add(1),
            }
        }
        spent += start.elapsed();
        assert_eq!(exif.fields().len(), 50);
    }
    report("exif_all_fields", CAMERAS, spent, read);
}

pub fn run() {
    jpegs();
    all_fields();
}

fn jpegs() {
    let mut random = Random::new(2);
    let mut spent = Duration::ZERO;
    let mut read = Checksum::new();
    for _ in 0..FILES {
        let mut file = Cursor::new(jpeg(&mut random));
        let start = Instant::now();
        let exif = Reader::new().read_from_container(&mut file).expect("reads");
        let taken = exif.get_field(Tag::DateTimeOriginal, In::PRIMARY).expect("has a date");
        let shown = taken.display_value().to_string();
        let width = exif
            .get_field(Tag::PixelXDimension, In::PRIMARY)
            .and_then(|f| f.value.get_uint(0));
        let height = exif
            .get_field(Tag::PixelYDimension, In::PRIMARY)
            .and_then(|f| f.value.get_uint(0));
        spent += start.elapsed();
        if let Value::Ascii(texts) = &taken.value {
            read.add_bytes(texts[0].as_slice());
        }
        read.add_bytes(shown.as_bytes());
        read.add(u64::from(width.unwrap_or(0)));
        read.add(u64::from(height.unwrap_or(0)));
    }
    report("exif_read_jpeg", FILES, spent, read);
}
