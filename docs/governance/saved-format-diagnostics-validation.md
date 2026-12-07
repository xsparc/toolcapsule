# Validate saved format diagnostics: validation

Date: 2026-12-08. Baseline: `cb82598b3c187265119ee4130d281bb28c1af1ca`.

Windows / Rust 1.97.1: full locked offline Rust tests, three benchmark example tests, formatting and all-target Clippy with warnings denied passed. Four focused diagnostic tests passed. Unix-only link coverage is compiled only on Unix. Compiler cache hard-link fallback warnings did not prevent compilation.

The implementation/test snapshot digest below binds local results; the PR head
binds the final documentation and code. Independent review and hosted checks are
reported separately and are not implied by local verification.

Scope: Exercise every kind/error pair from the schema through the CLI, including a real emitted diagnostic. Reject arrays, duplicates, unknown fields, unsupported literals, invalid UTF-8, trailing data and oversized records. Preserve input bytes and sanitize failures.

Limitations: Format validity is not proof of the recorded failure or execution authority. Use stable operator-controlled directories: the portable pre-open metadata check is not an atomic no-follow or nonblocking open. No dependencies or runtime capabilities change. Error output for this new command uses kind `configuration_bundle_verification_diagnostic`; it is distinct from the saved input contract.

Snapshot SHA-256: `4572bc4b43706e22ac5fa5e54914e5f6266b61ead609eda2896f6199a154b9d8`.
Method: sorted relative filenames and canonical LF bytes, each terminated with NUL.
Only platform line endings differ from the local test inputs.
Files: `Cargo.lock`, `Cargo.toml`, `src/bundle_verification.rs`, `src/main.rs`, `tests/saved_diagnostic.rs`, `tests/verification_diagnostic.rs`.

Static governance and the strict gate dated 2026-12-08 passed.
The full Rust suite contained 96 passing tests; four governance regressions passed.
