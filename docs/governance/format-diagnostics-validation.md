# Validation: format diagnostics

2026-12-06, local Windows verification.

`cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`,
`cargo test --locked` and all three benchmark-example tests passed.
Four governance regression tests passed. The new CLI regression compares the
checked-in schema with the emitted schema and checks sanitized failure records.
The existing real WASI fixture tests passed.

Static and dated strict governance (`--as-of 2026-12-06 --strict`) passed.
The project-specific checker is used because the plugin checker validates the
OpenSteward repository identity. Public diff, file scope and whitespace were
reviewed. No live service, deployment, release or merge was performed. Hosted CI
results belong to the draft PR and are not asserted by these local results.

The evidence review covers current index/reference integrity, this implementation
and its documented semantics. Historical runtime reports retain their original
scope and dates; this review is not dependency or runtime recertification.
