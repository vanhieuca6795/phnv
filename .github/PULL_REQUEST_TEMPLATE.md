## What changed

Describe the problem and the change in a few lines.

## Why it is safe

Explain bounds on new reads, allocations, loops, and decoding; note any change
to read-only source access, recovery output, or updates.

## Checks

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo test --locked`
- [ ] `cargo clippy --locked --all-targets -- -D warnings`
- [ ] Translation audit passes if UI text changed
- [ ] Format/truncation/mutation tests added for parser changes
- [ ] `CHANGELOG.md` updated for user-visible or security changes

## Related issue

Link the issue or describe the report.
