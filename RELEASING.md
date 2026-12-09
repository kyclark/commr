# Releasing commr

commr is published in three places, all built from the same Rust code
by one workflow, `.github/workflows/release.yml`, when a `vX.Y.Z` tag is
pushed:

| Where | What users run |
|---|---|
| crates.io | `cargo install commr` |
| PyPI | `pip install commr`, `uv tool install commr` |
| GitHub release | download a binary |

The workflow:

1. checks that the tag matches the version in `Cargo.toml` and that
   `CHANGELOG.md` has an entry for it (`.github/check-version.sh`),
2. runs CI (`ci.yml`: formatting, tests, clippy, and `cargo install
   --locked` on Linux, macOS, and Windows),
3. builds the PyPI wheels and sdist,
4. publishes to crates.io and PyPI,
5. creates the GitHub release, with notes copied from `CHANGELOG.md`,
   and attaches binaries for Linux (x86_64), macOS (Intel and Apple
   Silicon), and Windows (x86_64).

Each step runs only if the ones before it succeed, so a failed check,
test, or build publishes nothing. Commits to `main` publish nothing.

## How the PyPI package works

The PyPI package contains no Python code. [maturin](https://www.maturin.rs)
(`bindings = "bin"` in `pyproject.toml`) packages the compiled `commr`
binary into wheels, one per platform. `pip install commr` downloads the
wheel for the user's platform and puts the binary on their PATH; no Rust
toolchain is needed. On a platform with no wheel, pip falls back to the
sdist and compiles it, which does need Rust.

The version lives only in `Cargo.toml`. `pyproject.toml` declares
`dynamic = ["version"]`, so maturin copies the Cargo version into the
wheels. Installed copies do not update themselves: users run
`cargo install commr`, `pip install -U commr`, or `uv tool upgrade commr`.

## One-time setup: trusted publishing

The workflow stores no tokens. crates.io and PyPI each accept a
short-lived token from GitHub for this repository and workflow only.

- **crates.io**: commr → Settings → Trusted Publishing → add a GitHub
  publisher: owner `kyclark`, repository `commr`, workflow
  `release.yml`, environment `release`.
- **PyPI**: before the first PyPI release, the project does not exist
  yet, so add a "pending publisher" at
  https://pypi.org/manage/account/publishing/: project name `commr`,
  owner `kyclark`, repository `commr`, workflow `release.yml`,
  environment `pypi`. After the first upload it becomes the project's
  regular trusted publisher (commr → Settings → Publishing).

Renaming the workflow file or an environment breaks publishing until
these entries are updated.

## Release steps

1. Make sure CI passed on `main`.
2. Bump `version` in `Cargo.toml` (e.g., `0.2.1`), then run `cargo build`
   so `Cargo.lock` picks up the new version. `Cargo.lock` is committed
   and published, so every install uses exactly the tested dependency
   versions.
3. Add a `## [0.2.1] - YYYY-MM-DD` section to the top of `CHANGELOG.md`.
4. Check, commit, tag, and push:
   ```
   .github/check-version.sh 0.2.1
   git commit -am "Bump version to 0.2.1"
   git tag -a v0.2.1 -m "Release commr version 0.2.1"
   git push origin main v0.2.1
   ```
   Or make the version bump in a pull request, merge it, and then tag
   `main`.
5. Watch the run at https://github.com/kyclark/commr/actions (or
   `gh run list`). When it succeeds, https://crates.io/crates/commr and
   https://pypi.org/project/commr/ show the new version, and the GitHub
   release has four binaries attached.
6. Check what users get: `cargo install commr` and
   `uv tool install commr`, then `commr --version`.

To check the wheels without publishing, run the workflow by hand: Actions
→ Release → Run workflow (or `gh workflow run release.yml`). It stops
after building them; download them from the run's artifacts.

## Building wheels locally

```
uvx maturin build --release      # wheel in target/wheels/
uvx maturin sdist
```

Use `uvx maturin` (or `uv tool install maturin`): a maturin built for
Intel Macs fails on Apple Silicon with a `libxcrun.dylib` architecture
error.

## If something goes wrong

- **A version can never be re-uploaded to crates.io or PyPI**, even
  after yanking or deleting it. Fix the problem and release the next
  version. A broken version can be yanked so new installs skip it:
  `cargo yank --version X.Y.Z` (needs a token with the yank scope) or
  the crate's page on crates.io; on PyPI, the release's page.
- **The check fails** (tag does not match): delete the tag, fix
  `Cargo.toml` or `CHANGELOG.md`, and tag again. Nothing was published.
  ```
  git tag -d v0.2.1 && git push origin :refs/tags/v0.2.1
  ```
- **macOS jobs cancelled with "not acquired by Runner ... capacity
  constraints"**: GitHub had no macOS runner free. Re-run only the
  failed jobs; the rest continues once they pass:
  ```
  gh run rerun <run-id> --failed
  ```
- **One registry published and the other failed** (e.g., an
  authentication error): fix the trusted publisher entry above and
  re-run the failed job. The registry that succeeded is not touched
  again. The GitHub release waits until both have succeeded.
- **Publishing succeeded but the GitHub release or a binary failed**:
  re-run the failed jobs.
- **Publishing by hand**: `cargo publish` still works from a clean
  checkout of the tag, with your own crates.io token.

## History

0.1.0 could not be installed on Rust 1.80 and later (a dependency pinned
an old `time` crate) and is yanked. The monthly scheduled CI run exists
to catch that kind of breakage early. 0.2.0 is the first release on PyPI.
