# Changelog

## [0.2.0] - 2026-12-09

### Added

- Published on PyPI: `pip install commr` or `uv tool install commr`
  installs the same compiled program, with no Rust toolchain needed.
- Prebuilt binaries for Linux, macOS (Intel and Apple Silicon), and
  Windows are attached to each GitHub release.

### Fixed

- `cargo install commr` failed on Rust 1.80 and later: 0.1.0 depended on
  `cargo-release`, whose dependency `time` 0.3.34 no longer compiles.
  That dependency is gone, and `Cargo.lock` is now committed so the
  published one is tested.
- A line that was not valid UTF-8 ended the file without an error, so
  every later line in that file was reported as missing from it. Input
  is now read and compared as bytes.
- A directory given as an input was read as an empty file. Read errors
  are now reported with the file name.
- `-i` printed lines lowercased. It now ignores case only when comparing
  and prints lines as they are; a common line is printed as it appears
  in file1, as in `comm -i`.
- Output to a closed pipe (e.g., `commr a b | head`) panicked. It now
  stops quietly.

### Changed

- Unsorted input is now an error naming the file and line, instead of
  silently producing wrong output. Sort inputs with `LC_ALL=C sort` (or
  `LC_ALL=C sort -f` with `-i`); see "Sorting" in the README.
- Output is buffered, about 12 times faster on large inputs.
- License metadata is now `MIT` (unchanged license), with valid
  crates.io categories and keywords.

## [0.1.0] - 2024-03-04

Initial release.
