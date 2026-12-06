# ADR 0027: Format diagnostics

Status: accepted
Date: 2026-12-06

## Decision and acceptance


`toolcapsule configuration-bundle-verification-diagnostic-schema` prints the closed
v1 failure contract shared by saved verification response and batch-receipt checks.
The three fields are schema_version, kind and error. Kind identifies the response
or batch-receipt format; error uses the fixed existing error-code vocabulary.
Failures remain JSON on stderr with exit 2 and no successful stdout. Batch item
categories inside a successful counts receipt retain their separate schema.

The schema does not validate files or assert that an underlying evidence check
ran. Paths, inputs and exception chains are never diagnostic fields. Existing
success receipts, default failure bytes and guest runtime behavior are unchanged.

Acceptance: the contract and negative cases in `tests/verification_diagnostic.rs` pass,
existing tests and required lint/build checks pass, and strict governance passes.
Scope excludes live services, releases and changing retained encodings.

Research: `docs/governance/format-diagnostics-direction.md`. Verification: `docs/governance/format-diagnostics-validation.md`.
