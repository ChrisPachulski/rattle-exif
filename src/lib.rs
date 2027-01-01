//! Exif attributes of image files with no dependencies: the reading half of kamadak-exif 0.6.2
//! under the same names.
//!
//! Programs switch with `use rattle_exif as exif;`. The code is ported from that crate (see
//! NOTICE) and checked against it by `oracle/`. Its writer, its `continue_on_error`
//! option and the `UIntValue` view are left out.

#[cfg(test)]
#[macro_use]
mod tmacro;

mod endian;
mod error;
mod exifimpl;
mod isobmff;
mod jpeg;
mod png;
mod reader;
mod tag;
mod tiff;
mod util;
mod value;
mod webp;

pub use crate::error::Error;
pub use crate::exifimpl::Exif;
pub use crate::reader::Reader;
pub use crate::tag::{Context, Tag};
pub use crate::tiff::{DateTime, Field, In};
pub use crate::value::Value;
pub use crate::value::{Rational, SRational};

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    /// Little-endian TIFF data: IFD0 with a DateTime and a pointer to an Exif IFD that has
    /// DateTimeOriginal and the two pixel dimensions, one of them a SHORT.
    fn tiff() -> Vec<u8> {
        fn entry(out: &mut Vec<u8>, tag: u16, kind: u16, count: u32, value: u32) {
            out.extend_from_slice(&tag.to_le_bytes());
            out.extend_from_slice(&kind.to_le_bytes());
            out.extend_from_slice(&count.to_le_bytes());
            out.extend_from_slice(&value.to_le_bytes());
        }
        let mut out = b"II\x2a\0\x08\0\0\0\x02\0".to_vec();
        entry(&mut out, 0x0132, 2, 20, 80);
        entry(&mut out, 0x8769, 4, 1, 38);
        out.extend_from_slice(&[0; 4]);
        out.extend_from_slice(&[3, 0]);
        entry(&mut out, 0x9003, 2, 20, 100);
        entry(&mut out, 0xa002, 4, 1, 1920);
        entry(&mut out, 0xa003, 3, 1, 1080);
        out.extend_from_slice(&[0; 4]);
        out.extend_from_slice(b"2023:06:14 10:20:30\0");
        out.extend_from_slice(b"2021:03:04 05:06:07\0");
        out
    }

    fn check(file: Vec<u8>) {
        let exif = Reader::new()
            .read_from_container(&mut Cursor::new(file))
            .unwrap();
        let original = exif.get_field(Tag::DateTimeOriginal, In::PRIMARY).unwrap();
        assert!(matches!(&original.value,
                         Value::Ascii(v) if v[0].as_slice() == b"2021:03:04 05:06:07"));
        assert_eq!(original.display_value().to_string(), "2021-03-04 05:06:07");
        let taken = exif.get_field(Tag::DateTime, In::PRIMARY).unwrap();
        assert_eq!(taken.display_value().to_string(), "2023-06-14 10:20:30");
        let uint = |tag: Tag| exif.get_field(tag, In::PRIMARY).and_then(|f| f.value.get_uint(0));
        assert_eq!(uint(Tag::PixelXDimension), Some(1920));
        assert_eq!(uint(Tag::PixelYDimension), Some(1080));
        assert!(exif.get_field(Tag::DateTime, In::THUMBNAIL).is_none());
        assert_eq!(exif.fields().len(), 4);
    }

    #[test]
    fn reads_dates_and_dimensions() {
        let tiff = tiff();
        check(tiff.clone());

        let mut jpeg = b"\xff\xd8\xff\xe1".to_vec();
        jpeg.extend_from_slice(&(tiff.len() as u16 + 8).to_be_bytes());
        jpeg.extend_from_slice(b"Exif\0\0");
        jpeg.extend_from_slice(tiff.as_slice());
        jpeg.extend_from_slice(b"\xff\xd9");
        check(jpeg);

        let mut png = b"\x89PNG\x0d\x0a\x1a\x0a".to_vec();
        png.extend_from_slice(&(tiff.len() as u32).to_be_bytes());
        png.extend_from_slice(b"eXIf");
        png.extend_from_slice(tiff.as_slice());
        png.extend_from_slice(b"CRC_");
        check(png);

        let mut webp = b"RIFF".to_vec();
        webp.extend_from_slice(&(tiff.len() as u32 + 12).to_le_bytes());
        webp.extend_from_slice(b"WEBPEXIF");
        webp.extend_from_slice(&(tiff.len() as u32).to_le_bytes());
        webp.extend_from_slice(tiff.as_slice());
        check(webp);
    }

    #[test]
    fn refuses_other_files() {
        let read = |data: &[u8]| Reader::new().read_from_container(&mut Cursor::new(data.to_vec()));
        assert!(matches!(read(b"GIF89a"), Err(Error::InvalidFormat("Unknown image format"))));
        assert!(matches!(read(b""), Err(Error::InvalidFormat("Unknown image format"))));
        assert!(matches!(read(b"\xff\xd8\xff\xd9"), Err(Error::NotFound("JPEG"))));
        assert!(matches!(read(b"MM\0\x2a"), Err(Error::InvalidFormat("Truncated TIFF header"))));
    }
}
