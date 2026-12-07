# Validate saved format diagnostics

Status: accepted
Date: 2026-12-08

## Scope and acceptance

Add `configuration-bundle-verification-diagnostic-check PATH` and a bounded SDK validator for the published diagnostic schema. Keep the two admitted kinds and five error codes. Read at most 4096 bytes plus a sentinel, reject final symlinks/nonregular files, and return fixed validity-only JSON.

Exercise every kind/error pair from the schema through the CLI, including a real emitted diagnostic. Reject arrays, duplicates, unknown fields, unsupported literals, invalid UTF-8, trailing data and oversized records. Preserve input bytes and sanitize failures.

## Rationale and alternative

Check retained format diagnostics without opening packages, trust stores or guest components. The alternative is manual JSON inspection/extraction, which leaves format mistakes undetected. This bounded extension follows the existing offline workflow without changing runtime, service or storage behavior.

See [the direction brief](../governance/saved-format-diagnostics-direction.json) for current primary-source review. The maintainer requested milestone selection, implementation and a draft PR; merge and release remain separate decisions.

## Limits

Format validity is not proof of the recorded failure or execution authority. Use stable operator-controlled directories: the portable pre-open metadata check is not an atomic no-follow or nonblocking open. No dependencies or runtime capabilities change. Error output for this new command uses kind `configuration_bundle_verification_diagnostic`; it is distinct from the saved input contract.
