<h1 align="center">rattle_exif</h1>

<p align="center"><em>A photo can say when it was taken. This asks it.</em></p>

Reads Exif attributes of image files in [Rattle](https://github.com/anthropics/rattle) and Rust, with no dependencies: a port of
the reading half of [kamadak-exif](https://github.com/kamadak/exif-rs) 0.6.2 under the same names.

## Features

- **Five kinds of file.** JPEG, PNG, WebP, TIFF and HEIF.
- **The names you know.** `Reader`, `Exif`, `Field`, `Tag` and `In`, as in kamadak-exif.
- **Checked against the original.** `oracle/` holds it against kamadak-exif 0.6.2.

## Usage

With Bazel, in your `MODULE.bazel`:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "/path/to/rattle/rattle")

bazel_dep(name = "rattle_exif")
local_path_override(module_name = "rattle_exif", path = "../rattle-exif")
```

and `"@rattle_exif//:rattle_exif"` in the `deps` of your crate. `rattle` is the `rattle/` folder of a checkout of
[Rattle](https://github.com/anthropics/rattle) whose compiler is built; change its path in this repository's
`MODULE.bazel` too if you build here.

With cargo (Rust 2024 edition; tested with 1.96): `rattle_exif = { path = "../rattle-exif" }`.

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

```mermaid
%%{init: {"flowchart": {"defaultRenderer": "elk"}} }%%
flowchart TD
    file[/"image file"/] --> reader["Reader::read_from_container"]
    reader --> kind{"which container?"}
    kind -->|"JPEG, PNG, WebP, HEIF"| take["get_exif_attr"]
    kind -->|"TIFF"| raw["Reader::read_raw"]
    take --> raw
    raw --> exif[\"Exif: get_field, fields"/]
```

## What was tested

- 35 unit tests, which pass under rustc (`cargo test`) and under Rattle (`bazel test //:rattle_exif_test`).
- 1 test in `oracle/` against kamadak-exif 0.6.2, passing: `cd oracle && cargo test --release`. It compares the
  byte order, every field and every error that both give for 60,000 files made by the test and for 180,000 damaged
  copies.
- `bench/` prints the same checksum when rustc and when Rattle compiled it. No speed is claimed here.

## Proof status

The Rattle build of this crate and of its tests is proved (`bazel build //:rattle_exif` checks it), with Rattle at commit
`3237c149`. For `.rs` files such a proof means memory safety, no undefined behaviour, and nothing more. There are no
contracts here, so nothing is proved about what the functions return, and the code can still panic, run forever or
give wrong answers. Builds by cargo are not covered.

## Limits

- Reading only. kamadak-exif's writer, its `continue_on_error` option and its `UIntValue` view are left out.
- x86-64 Linux is the only platform that was tested.

## Credits

This is a port of kamadak-exif by KAMADA Ken'ichi, which is under the BSD 2-Clause License. That licence is in
`NOTICE` and has to stay with copies and binaries. What was added is under the MIT License in `LICENSE`.
