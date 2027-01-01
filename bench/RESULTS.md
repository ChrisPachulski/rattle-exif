# Speed

Medians of 9 runs, in nanoseconds. Less is better.

| Workload | rattle_exif, Rattle | rattle_exif, rustc | kamadak-exif 0.6.2, rustc |
|---|---:|---:|---:|
| exif_read_jpeg, one file | 706 | 1104 | 1209 |
| exif_all_fields, one file | 2946 | 5148 | 5166 |

- `exif_read_jpeg` reads 10,000 small JPEG files and asks for a date and two sizes.
- `exif_all_fields` reads the TIFF data of 10,000 files with 50 fields each, one of them a maker note of 8,000 bytes, and decodes every field.

Under rustc this library is not slower than kamadak-exif on `exif_all_fields` and faster on `exif_read_jpeg`, by less than the runs of
one program differ. The lead in the first column comes with the other compiler, so it says nothing about the code alone. The runs of kamadak-exif weren't
all quiet: see the raw numbers. showexif-engine, another Rattle library for Exif, was not timed. The files are made by the benchmark, not by cameras.

Each program took its turn 9 times, at 8:42 AM PST on 2027-01-01, on an Intel Core i9-10910 (20 threads), x86-64 Linux in a container. No other build or
test ran in the container meanwhile. The host's other work wasn't stopped. rustc 1.96.1 in release mode; Rattle at `3237c149` with `o3`. The checksums
cover every result, and are the same for all three.

```sh
bazel build //bench:bench_exif && bazel-bin/bench/bench_exif    # rattle_exif, Rattle
(cd bench && cargo run --release)                              # rattle_exif, rustc
(cd bench/original && cargo run --release)                     # kamadak-exif 0.6.2, the same source
```

## Raw numbers

Program, workload, iterations, nanoseconds for all of them, checksum. `rust` is this library with rustc, `original` is kamadak-exif.

```
rattle exif_read_jpeg 10000 7872613 e708e6c748863f4b
rattle exif_all_fields 10000 29457438 49aa19b174f1a077
rust exif_read_jpeg 10000 11955185 e708e6c748863f4b
rust exif_all_fields 10000 53668658 49aa19b174f1a077
original exif_read_jpeg 10000 12396535 e708e6c748863f4b
original exif_all_fields 10000 53414555 49aa19b174f1a077
rattle exif_read_jpeg 10000 8437450 e708e6c748863f4b
rattle exif_all_fields 10000 29685210 49aa19b174f1a077
rust exif_read_jpeg 10000 12244672 e708e6c748863f4b
rust exif_all_fields 10000 55547565 49aa19b174f1a077
original exif_read_jpeg 10000 12088701 e708e6c748863f4b
original exif_all_fields 10000 54576745 49aa19b174f1a077
rattle exif_read_jpeg 10000 8071176 e708e6c748863f4b
rattle exif_all_fields 10000 30004935 49aa19b174f1a077
rust exif_read_jpeg 10000 12376800 e708e6c748863f4b
rust exif_all_fields 10000 55830388 49aa19b174f1a077
original exif_read_jpeg 10000 20938640 e708e6c748863f4b
original exif_all_fields 10000 91007442 49aa19b174f1a077
rattle exif_read_jpeg 10000 8642136 e708e6c748863f4b
rattle exif_all_fields 10000 33286239 49aa19b174f1a077
rust exif_read_jpeg 10000 11579292 e708e6c748863f4b
rust exif_all_fields 10000 50499430 49aa19b174f1a077
original exif_read_jpeg 10000 11318515 e708e6c748863f4b
original exif_all_fields 10000 46671345 49aa19b174f1a077
rattle exif_read_jpeg 10000 7061792 e708e6c748863f4b
rattle exif_all_fields 10000 25999421 49aa19b174f1a077
rust exif_read_jpeg 10000 10665308 e708e6c748863f4b
rust exif_all_fields 10000 51480462 49aa19b174f1a077
original exif_read_jpeg 10000 15874572 e708e6c748863f4b
original exif_all_fields 10000 51656148 49aa19b174f1a077
rattle exif_read_jpeg 10000 6906962 e708e6c748863f4b
rattle exif_all_fields 10000 57752232 49aa19b174f1a077
rust exif_read_jpeg 10000 10718558 e708e6c748863f4b
rust exif_all_fields 10000 78069992 49aa19b174f1a077
original exif_read_jpeg 10000 15413937 e708e6c748863f4b
original exif_all_fields 10000 52126272 49aa19b174f1a077
rattle exif_read_jpeg 10000 6795600 e708e6c748863f4b
rattle exif_all_fields 10000 25644995 49aa19b174f1a077
rust exif_read_jpeg 10000 11039771 e708e6c748863f4b
rust exif_all_fields 10000 47354152 49aa19b174f1a077
original exif_read_jpeg 10000 10673299 e708e6c748863f4b
original exif_all_fields 10000 44916318 49aa19b174f1a077
rattle exif_read_jpeg 10000 6834404 e708e6c748863f4b
rattle exif_all_fields 10000 25712981 49aa19b174f1a077
rust exif_read_jpeg 10000 10741688 e708e6c748863f4b
rust exif_all_fields 10000 50065185 49aa19b174f1a077
original exif_read_jpeg 10000 10881878 e708e6c748863f4b
original exif_all_fields 10000 44431985 49aa19b174f1a077
rattle exif_read_jpeg 10000 7031703 e708e6c748863f4b
rattle exif_all_fields 10000 26336633 49aa19b174f1a077
rust exif_read_jpeg 10000 10563580 e708e6c748863f4b
rust exif_all_fields 10000 48330875 49aa19b174f1a077
original exif_read_jpeg 10000 11495097 e708e6c748863f4b
original exif_all_fields 10000 46447560 49aa19b174f1a077
```
