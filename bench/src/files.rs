//! Exif attributes read from small JPEG files.

use std::io::Cursor;
use std::time::{Duration, Instant};

use rattle_exif::{In, Reader, Tag, Value};

use crate::tools::{Checksum, Random, report};

const FILES: usize = 10_000;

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

pub fn run() {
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
