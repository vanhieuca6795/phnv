# Quality measurements and gates

This document records how Reclaim measures quality, what the current baselines
are, and which checks run in CI. The measurements were taken on 2026-12-18 on
Ubuntu 24.04 x86_64 with Rust 1.100.0 (pinned by `rust-toolchain.toml`).

## Quality gates

| Area | Command or workflow | Gate |
| --- | --- | --- |
| Unit and integration tests | `cargo test --locked` | All suites pass on Linux, Windows and macOS in [Desktop checks](../.github/workflows/build.yml) |
| Project audit | `cargo test --locked --test audit` | Zero findings; the unchecked-index baseline only goes down |
| Lints and formatting | `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings` | Clean with warnings denied |
| Supply-chain advisories | [Security checks](../.github/workflows/security.yml) `dependencies` and `build.yml` | No unknown advisories, yanked crates or expired exceptions; reviewed exceptions are pinned to exact versions |
| Fuzzing | [Security checks](../.github/workflows/security.yml) `fuzz` | Four AddressSanitizer targets, no crash; 120 s per target on push and pull request, 600 s per target weekly |
| Miri | [Security checks](../.github/workflows/security.yml) `miri` | Four targeted safety tests pass under Miri on pinned `nightly-2026-10-23` |
| Line coverage | [Quality metrics](../.github/workflows/quality.yml) `coverage` | `cargo-llvm-cov` total line coverage at or above the gate in the workflow; `lcov.info` uploaded as an artifact |
| Mutation testing | [Quality metrics](../.github/workflows/quality.yml) `mutation`, `.cargo/mutants.toml` | Weekly run mutates changed Rust source files in the latest commit and uploads `mutants.out/`; survivors are reviewed |
| Scanner benchmark | `cargo bench --locked --bench scanner` | No unexplained throughput regression above 5% against the recorded baseline |

## Scanner benchmark

The benchmark in `benches/scanner.rs` scans a deterministic 4 MiB image filled
with dense mixed bytes (no long zero runs) through the public
`scan_reader` and `SourceReader` APIs. It measures an unaligned stream
(`alignment = 1`) and a 512-byte sector-aligned device stream (`alignment = 512`).
It is a regression smoke check for the signature-search hot path, not a
measurement of real drives or filesystems; real mostly-empty media benefits
from the zero-run fast path.

| Case | Before hot-path fix | After hot-path fix | Change |
| --- | --- | --- | --- |
| `scanner/raw_stream_4mib` | 3.02 s estimate, 1.32 MiB/s | 0.143 s, 28.0 MiB/s | about 21x faster |
| `scanner/sector_aligned_512_4mib` | 2.25 s estimate, 1.78 MiB/s | 0.136 s, 29.4 MiB/s | about 16.5x faster |

The fix added an early return in `ScanMedia::allows_signature` for `ScanMedia::ALL`
instead of running the category lookup on every scanned byte during a full
scan. Baseline runs used 20 samples; the recorded result uses 10 samples
(`cargo bench --locked --bench scanner`). When reviewing a change, compare the
`change:` block that Criterion prints against the previous run on the same
machine; do not compare across machines.

## Coverage baseline

Command:

```sh
cargo llvm-cov --locked --lcov --output-path lcov.info --fail-under-lines "$COVERAGE_MIN_LINES"
```

Measured with `cargo-llvm-cov 0.9.4` on 2026-12-18: **79.25% line coverage**
(10,752 of 13,567 lines across 43 source files). Low spots with clear room to
grow are `src/main.rs` (57.0%), `src/ntfs.rs` (70.6%), `src/updates.rs` (73.3%),
`src/updater.rs` (74.6%) and `src/drives/linux.rs` (75.3%); the core library
(`src/lib.rs`) is 88.1% and `src/formats.rs` is 89.3%.

The workflow sets `COVERAGE_MIN_LINES` in `.github/workflows/quality.yml` to
the current floor of **78%**. Raise it when coverage improves; do not lower it
to make a pull request pass without an explicit maintainer decision.
`cargo-llvm-cov` excludes test and benchmark sources from the report by
default. The baseline above was measured on Linux x86_64; platform-only code
for Windows and macOS is not instrumented on that host.

## Mutation baseline

`cargo-mutants 27.1.0` reads `.cargo/mutants.toml`, which focuses mutation
generation on the core scanning, parsing, allocation and recovery modules and
skips platform discovery, UI, diagnostics and update-installation code. Run a
local check with:

```sh
cargo mutants
cargo mutants -f src/detection.rs
```

The weekly workflow only mutates Rust source lines changed in the latest commit
(`git diff HEAD^ HEAD -- 'src/*.rs' 'src/**/*.rs'`) to keep the job bounded.
Surviving mutants should either gain a focused test or be justified in the
pull request that introduced the code. The workflow uploads `mutants.out/` for
inspection.

## Local quality checks

Run these before a release or after touching the scanner hot path:

```sh
cargo fmt --all -- --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --manifest-path tools/Cargo.toml
cargo clippy --locked --manifest-path tools/Cargo.toml --all-targets -- -D warnings
cargo bench --locked --bench scanner
cargo llvm-cov --locked --lcov --output-path lcov.info
cargo mutants -f src/detection.rs
```

Fuzzing and Miri commands are in [fuzz/README.md](../fuzz/README.md) and the
[security review](security-review.md). CI runs the short versions of those jobs;
longer local runs are recommended when changing parsers or source reads.
