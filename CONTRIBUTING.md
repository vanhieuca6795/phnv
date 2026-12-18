# Contributing to Reclaim

Thanks for helping improve Reclaim. Before changing code, read
[docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) and
[docs/TESTING.md](docs/TESTING.md). The project keeps strict safety and
testing rules on purpose, especially for code that reads untrusted disk data.

## Set up

Install Rust with [rustup](https://rustup.rs) (the pinned toolchain comes from
`rust-toolchain.toml`), then on Ubuntu install the GUI development headers:

```sh
sudo apt-get update
sudo apt-get install libfontconfig-dev
```

Build and run:

```sh
cargo run --release --locked
```

## Checks before a pull request

Run all of these locally:

```sh
cargo fmt --all -- --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

When changing Windows-only code, also run:

```sh
cargo clippy --locked --target x86_64-pc-windows-gnu --all-targets -- -D warnings
```

When changing the tooling crate or fuzz harnesses, check those too:

```sh
cargo test --locked --manifest-path tools/Cargo.toml
cargo check --locked --manifest-path fuzz/Cargo.toml --bins
cargo check --locked --manifest-path fuzz/containers/Cargo.toml --bins
```

CI also runs `cargo-deny` against the RustSec advisory database, Miri on
selected safety tests, coverage reporting, and short AddressSanitizer fuzz
runs. See [docs/TESTING.md](docs/TESTING.md) and
[docs/QUALITY.md](docs/QUALITY.md) for details, thresholds, and the commands
for benchmarks and mutation testing.

## Rules that are easy to miss

- **Read-only sources:** scanning and export must never open a source for
  writing, change device permissions, or write next to a source file.
- **No panics on untrusted input:** do not add `unwrap`, `expect`, `panic`, or
  unchecked indexing or arithmetic in shipped code. Use `.get()` and explicit
  bounds. The project audit fails on these and on new unchecked indexes.
- **Bounded work:** every length, count, loop, allocation, and decoded output
  derived from scanned data needs an explicit limit. Add truncation, mutation,
  and boundary tests for every parser change.
- **No external programs:** do not use `std::process::Command`, shells, or
  helper apps. Use Rust code or the existing native platform APIs.
- **No silent suppressions:** use `#[expect(lint, reason = "...")]` with a
  real reason; `#[allow]` is denied. A finding can be accepted only with a
  scoped `// audit-allow(RULE): reason` comment next to the code.
- **No em dashes in user-facing text:** the project audit rejects them in
  Markdown, locale, and UI files.
- **Translations:** every UI message needs a key in all catalogs in
  `locales/`, with placeholders and UI defaults in step. Run the translation
  audit tests after changing text.
- **Fuzz lockfiles:** after dependency updates, refresh both production and
  fuzz lockfiles together; the audit checks they match.
- **Never commit secrets or personal paths:** tests, fixtures, logs, and
  screenshots must not contain local user names or real credentials.

## Adding a file format

Each format needs a bounded extent probe, truncation and damaged-header
rejection, category mapping, a detection test, an export recheck, and an
update to [docs/FILE_FORMAT_RESEARCH.md](docs/FILE_FORMAT_RESEARCH.md) with a
primary specification reference. Add fixtures to the appropriate test module
and keep them small and project-owned.

## Adding a language

Catalogs live in `locales/`. Add a row to `locales/languages.txt` and a JSON
file with every English key and matching placeholders. Check wording for
recovery warnings carefully, keep mixed-direction data isolated, and run the
translation audit. See [locales/README.md](locales/README.md).

## Changelog and commits

Update [CHANGELOG.md](CHANGELOG.md) under `Unreleased` for user-visible
changes, security fixes, new formats, and behavior changes. Keep commits
focused and explain why the change is safe. By contributing, you agree your
changes are licensed under the repository's MIT License.

## Security reports

Do not open public issues for vulnerabilities. Follow [SECURITY.md](SECURITY.md).
