<h1 align="center">rattle_exif</h1>

<p align="center"><em>A photo can say when it was taken. This asks it.</em></p>

Reads Exif attributes of image files in [Rattle](https://github.com/anthropics/rattle) and Rust, with no dependencies: a port of
the reading half of [kamadak-exif](https://github.com/kamadak/exif-rs) 0.6.2 under the same names.

## Features

- **Five kinds of file.** JPEG, PNG, WebP, TIFF and HEIF.
- **The names you know.** `Reader`, `Exif`, `Field`, `Tag` and `In`, as in kamadak-exif.
- **Any bytes will do.** The part that reads the directories is proved: it gives exactly the entries that a definition of them gives,
  and refuses offsets that loop or point outside the file. [Proof status](#proof-status) has the contract.
- **Checked against the original.** `oracle/` holds it against kamadak-exif 0.6.2, also on damaged files.

## Usage

With Bazel, in your `MODULE.bazel`:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "/path/to/rattle/rattle")

bazel_dep(name = "rattle_exif")
git_override(
    module_name = "rattle_exif",
    remote = "https://github.com/ChrisPachulski/rattle-exif.git",
    branch = "main",  # or pin it: commit = "..."
)
```

and `"@rattle_exif//:rattle_exif"` in the `deps` of your crate. `rattle` is the `rattle/` folder of a checkout of
[Rattle](https://github.com/anthropics/rattle) whose compiler is built; change its path in this repository's
`MODULE.bazel` too if you build here.

With cargo (Rust 2024 edition; tested with 1.96): `rattle_exif = { git = "https://github.com/ChrisPachulski/rattle-exif" }`, or the path
of a clone.

```rust
use rattle_exif::{In, Reader, Tag};

let mut file = std::io::BufReader::new(std::fs::File::open("photo.jpg")?);
let exif = Reader::new().read_from_container(&mut file)?;
if let Some(field) = exif.get_field(Tag::DateTimeOriginal, In::PRIMARY) {
    println!("{}", field.display_value());
}
```

It finds Exif data in JPEG, PNG, WebP, TIFF and HEIF files.

## How it works

What is proved is in `core/`, in Rattle with contracts, and `core/twin/` is the same code for cargo.

```mermaid
%%{init: {"flowchart": {"defaultRenderer": "elk"}} }%%
flowchart TD
    file[/"image file"/] --> reader["Reader::read_from_container"]
    reader --> kind{"which container?"}
    kind -->|"JPEG, PNG, WebP, HEIF"| take["get_exif_attr"]
    kind -->|"TIFF"| raw["Reader::read_raw"]
    take --> raw
    raw --> parse["core: ifd::parse, proved"]
    parse -->|"refused"| error["Error::InvalidFormat"]
    parse --> exif[\"Exif: get_field, fields"/]
```

## Proof status

`bazel build //core:rattle_exif_core` checks the proof, with Rattle at commit `3237c149`. It adds no axioms, and nothing in `core/` is left
unproved. Every function there is `#[total]`: it ends and doesn't panic, for any bytes.

- **The entries.** The result is there exactly when the definition gives one, and then it has the same byte order and the same entries in
  the same order. Each value lies inside the file:

  ```
  pub fn parse(bytes: &[u8]) -> Result<Parsed, Fault>
      ensures { specs.found result ≡ specs.tiff bytes.now }
      ensures inside {
          (parsed : types.ifd-Parsed) → result ≡ Ok parsed → (i : ℕ) (entry : types.ifd-Entry)
              → get_elem? parsed.entries i ≡ Some entry
              → entry.offset + specs.unit entry.kind * entry.count ≤ length bytes.now
      }
  ```

  [core/specs/Tiff.antt](core/specs/Tiff.antt) has the definition, about 150 lines. A file is a header and a chain of at most 8 directories. An
  entry for Exif, GPS or interoperability data stands for the directory that it points to, which nothing may follow. A directory, an entry or a
  value that reaches beyond the end gives no result, and neither does a file in which two offsets lead to one directory. So a loop is always
  refused.
- **The numbers and texts in a value.** `words`, `longs`, `quads`, `pairs` and `texts` give what
  [core/specs/Number.antt](core/specs/Number.antt) defines, in either byte order.

**What the theorem leaves out:**

- Whether the definition is the one in the TIFF and Exif standards. It was written to match kamadak-exif, and only tests compare the two.
  The limit of 8 directories and the refusal of a repeated one are kamadak-exif's rules.
- Which of the eleven faults is reported, if there are several.
- How long it takes, and how much memory.
- Everything in `src/`: finding the data in JPEG, PNG, WebP and HEIF files, the names of tags, signed numbers and floats, and how values are
  shown. Its build (`bazel build //:rattle_exif`) is checked for memory safety and no more, so it can still panic, run forever or be wrong.
- Builds by cargo. That the twin does the same is tested.

## What was tested

- 38 unit tests, under rustc (`cargo test`) and under Rattle (`bazel test //:rattle_exif_test`). They include directories that loop, offsets one
  byte too far, and a file with 60,000 directories.
- 2 tests in `oracle/` against kamadak-exif 0.6.2: `cd oracle && cargo test --release`. The first compares the byte order, every field and
  every error that both give for 60,000 files and for 180,000 damaged copies. The second does so for 400,000 files of directories whose
  offsets often loop, overlap or lie outside: 148,669 were accepted by both, and the others refused by both with the same error.
- 11 mistakes planted in `core/src/`, one at a time. The proof build failed each time: 7 times at the contract that the mistake breaks, 3 times
  in a written step of a proof, and once only because a name in the proofs no longer fitted, which shows less.

The tests make their own files. No camera's file is among them.

## Speed

Compiled by Rattle, it takes a little under 60% of the time of kamadak-exif compiled by rustc on two workloads. Compiled by rustc, it is about as fast.
[bench/RESULTS.md](bench/RESULTS.md) has the numbers and the commands. showexif-engine, another Rattle library for Exif, was not timed.

## Limits

- **It does not match ExifTool's breadth**, nor that of libraries which aim for it. ExifTool knows the files of thousands of cameras. This one
  reads the tags of the Exif standard, and leaves a maker note as bytes. It reads no XMP, no IPTC, and no RAW format that isn't plain TIFF.
- Reading only. kamadak-exif's writer, its `continue_on_error` option and its `UIntValue` view are left out.
- x86-64 Linux is the only platform that was tested.

## Credits

This is a port of kamadak-exif by KAMADA Ken'ichi, which is under the BSD 2-Clause License. That licence is in
`NOTICE` and has to stay with copies and binaries. What was added is under the MIT License in `LICENSE`.
