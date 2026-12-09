# commr

Rust version of `comm`. The logic is in `src/lib.rs`; `src/main.rs`
only parses the arguments and calls `run()`. Only `Args` and `run` are
public: the crate also publishes a library, and anything `pub` becomes
API others can depend on.

## Behavior

commr matches `LC_ALL=C comm`, with one deliberate difference: `-1`,
`-2`, and `-3` SHOW columns (all are shown if none is given), where
`comm`'s flags HIDE them. The user chose to keep this; do not "fix" it.

- Lines are read and compared as bytes (input need not be UTF-8), so
  inputs must be in `LC_ALL=C sort` order. A line ending is `\n` or
  `\r\n`.
- Unsorted input is an error naming the file and line, raised when the
  line is read (`Input::next`).
- `-i` compares lowercased lines (Unicode for UTF-8 lines, ASCII
  otherwise), as `comm -i` does, but prints lines unchanged; a common
  line is printed as it appears in file 1.
- Output is buffered; a broken pipe ends quietly with success.

## Development

- `cargo test` runs the unit tests in `src/lib.rs` and the CLI tests in
  `tests/cli.rs`, which compare output with the files in
  `tests/expected/`.
- The expected outputs come from the system `comm`, not from commr:
  `./mk-outs.sh` regenerates them with `LC_ALL=C comm`, translating
  commr's show flags to comm's hide flags. When adding a test, add its
  line to `mk-outs.sh`, run it, and confirm `git status` shows only the
  new files. Test inputs must be sorted (`LC_ALL=C sort -c`), except the
  ones that test the unsorted error.
- `.gitattributes` keeps `tests/inputs` and `tests/expected` byte for
  byte; without it, git on Windows converts them to `\r\n` and the tests
  fail.
- CI (`.github/workflows/ci.yml`) runs `cargo fmt --check`, then tests,
  clippy (`-D warnings`), and `cargo install --locked` on Linux, macOS,
  and Windows. Run `cargo fmt` (80 columns, `rustfmt.toml`) and
  `cargo clippy --all-targets -- -D warnings` before committing.
- `Cargo.lock` is committed; use `--locked` so it is what gets tested.

## Releases

Read `RELEASING.md` before changing the version, tags, `pyproject.toml`,
or `.github/workflows/`. Key facts:

- Pushing a `vX.Y.Z` tag runs `release.yml`, which publishes to
  crates.io and PyPI and creates the GitHub release with binaries.
  Commits to `main` publish nothing.
- The PyPI package `commr` is this Rust binary packaged by maturin
  (`bindings = "bin"`), not Python code. The version lives only in
  `Cargo.toml`; `pyproject.toml` reads it. A release also needs a
  matching `CHANGELOG.md` entry, or the workflow stops.
- Do not push tags, run `cargo publish`, or upload to PyPI without the
  user's explicit go-ahead: crates.io and PyPI never allow a version to
  be re-uploaded.
- Build wheels locally with `uvx maturin ...`, not a system maturin.
