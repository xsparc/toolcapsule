# Roadmap

## TC009: verified preparation cache

After TC008's merge, delegated scope selection prioritizes measured preparation
reuse. ADR 0005 defines bounded LRU retention with current authority checks on hits,
fresh guest state and benchmark validation.

## TC008: shared execution admission

Delegated research/scope selection continues after TC007's merge. ADR 0004 adds
one cloneable, fail-fast pool across callers with atomic batch-window admission
and cancellation-safe reservation ownership. See docs/pool.md.

## TC007: bounded batch execution

The 2026-10-19 next-milestone request continues delegated scope selection and draft
delivery. ADR 0003 adds ordered batches with count/concurrency/byte admission,
fresh guest state and owned cancellation. See docs/batch.md for integration limits.

The initial delivery used three dependent PRs, now merged. Bootstrap main
contained repository metadata; subsequent approved slices are recorded below.

| Slice | Outcome | Acceptance |
| --- | --- | --- |
| TC001 | Signed packages and architecture | Signature, digest, strict-schema, capability and budget admission tests; governance gate |
| TC002 | Constrained WASI runtime and replay | Real component execution, denied I/O, resource exhaustion, fresh state, audit and replay tests |
| TC003 | CLI, MCP, examples and CI | End-to-end signing/execution/replay; MCP lifecycle and error tests; portable CI |

## Next milestone: TC005 execution measurements

The 2026-10-18 request delegates research, next-scope selection, delivery and a
draft PR. ADR 0002 selects a bounded prepared-execution benchmark with separate
phase timings and fixture correctness checks. TC004 was the MCP correction.

Later work requires a bounded accepted scope: WASI 0.3 async ABI; brokered
read-only filesystem and domain-restricted HTTP; external secret handles;
tenant authentication and quotas; signed registry distribution; independent
sandbox review; measured cache and throughput tuning. Subprocess access is
deferred until an independently isolated broker exists.

Ongoing stewardship reviews dependency/security changes, CI failures, open PRs,
and user needs. It produces proposals and bounded reviewable changes. It never
authorizes merges, deployment, releases, paid services, or contacting people.

## TC006: governance validation under optimization

A bounded maintenance correction keeps evidence checks active with Python -O
and -OO. Acceptance covers valid evidence, malformed metadata, missing or
escaping references, broken traceability, deferred-work rationale and freshness.
Synthetic CLI regressions run in the existing platform matrix. The runtime,
capability policy, guest ABI and replay profile are unchanged.

## TC011: trusted audit checkpoints

The 2026-10-22 request continues delegated scope selection and draft delivery.
ADR 0007 closes the retained-chain-head verification gap without depending on
TC010's catalog PR #14 (subsequently closed unmerged). Acceptance covers anchored prefix/exact verification,
exclusive checkpoint export and valid rewrite/truncation rejection.

## TC012: Signed audit checkpoints

The delegated 2026-10-23 scope continues the merged evidence milestone.
Decision: `docs/decisions/0008-signed-audit-checkpoints.md`.
Acceptance: Round-trip authentication, tampering and wrong-domain rejection, revocation, strict schema and size admission, CLI exclusive output, required trust and prefix/exact verification.

## TC013: Package preflight

The delegated 2026-10-25 scope closes a bounded workflow gap on current main.
Decision: `docs/decisions/0009-package-preflight.md`.
Acceptance: Real WASI fixture identity and profile; malformed source, absent command export and unresolved imports fail; valid signed invalid source distinguishes verify from preflight; trust/digest denial precedes compilation; trapping start and command code are not run.

## TC014: Wasmtime security patch

Pin the current 49.x line to 49.0.4 for the published AArch64 compiler advisory.
Acceptance includes dependency resolution, a new runtime profile, rejection of
legacy-profile replay and the existing isolation, preflight, cache, pool,
checkpoint and governance regressions. The guest ABI and capability policy stay
within the existing design. No Wasmtime 50 migration or new external capability
is included.

## TC015: Explicit signed resource budgets

The delegated 2026-10-26 scope extends an existing admitted contract.
Decision: `docs/decisions/0010-signed-resource-budgets.md`.
Acceptance: Custom limits appear unchanged in authenticated preflight output; input enforcement rejects oversized invocation; stricter host policy rejects the package; unknown/missing/zero/too-small/oversized limits fail before output; default packaging and non-overwrite behavior remain covered.

## TC016: Configuration templates

Delegated 2026-10-27 milestone. Decision: `docs/decisions/0011-configuration-templates.md`.

1. Generate validated limits JSON for `pack --limits`.
2. Generate deny-by-default host-policy JSON, optionally using explicit limits.

Acceptance: Generated limits round-trip through the existing contract. Generated policy denies a signed package until an operator explicitly adds its tool to the allowlist. Invalid and oversized limits produce no output; existing files are never overwritten.

## TC017: Offline configuration validation

The [recorded handoff](governance/handoff-2026-10-27.md) is implemented in TC018.

Delegated 2026-10-27 milestone. Decision: `docs/decisions/0012-configuration-validation.md`.

1. Validate limits files offline.
2. Validate policy files offline with explicit empty-allowlist reporting.

Acceptance: Generated defaults pass both commands; invalid, unknown-field and oversized files fail with exit 2 and no success JSON. Policy checks reject duplicate/unusable names, zero component caps and invalid limits. Valid empty allowlists report denies_all_tools=true. Inputs stay unchanged and diagnostics do not echo supplied fields.

## TC018: Trust validation and budget-fit reporting

TC019 implements the [retained handoff](governance/handoff-2026-10-28.md).

Delegated 2026-10-28 milestone. Decision: `docs/decisions/0013-trust-budget-checks.md`.

1. Validate trust-store IDs and public keys offline.
2. Report requested budget fit using shared admission comparisons.

Acceptance: Empty and valid trust maps pass; duplicate/escaped-equivalent IDs, malformed types, invalid/weak/incorrect-length keys, trailing data and oversized inputs fail. Equality fits; each exceeded budget matches actual package denial. CLI differentiates fit, non-fit and invalid input, reports no raw input and leaves files unchanged.

## TC019: Validation diagnostics and configuration acceptance

Add --json-errors to the four existing checks and a temporary synthetic configuration workflow tested by the current CI matrix.

Decision: docs/decisions/0014-validation-diagnostics.md.
Acceptance: Fixed JSON codes and unchanged 0/1/2 exits; no input echo; synthetic signed fixture preflight with explicit allowlist and budget denials.
Next iteration: docs/next-milestone.md (planned only).

## TC020: Configuration contracts

Implemented the saved 2026-10-29 handoff. Decision: `docs/decisions/0015-configuration-contracts.md`.
Acceptance and limitations: `docs/governance/configuration-contracts-validation.md`.
Next five tasks: `docs/next-milestone.md` (planned only).

## TC021: Retained configuration verification

Implements the retained handoff from 2026-10-31. Design: `docs/decisions/0016-retained-configuration.md`.
Acceptance: `docs/governance/retained-configuration-validation.md`. Next tasks: `docs/next-milestone.md`.

## TC022: Configuration difference (2026-11-05)

Completed the saved milestone with bounded, non-executing retained-evidence checks.
See `docs/decisions/0017-configuration-difference.md`, `docs/configuration-difference.md` and `docs/governance/configuration-difference-validation.md`.
The next five tasks in `docs/next-milestone.md` are planned only.

## TC023: Retained differences (2026-11-07)

Implemented the saved retained-evidence tasks. Decision: `docs/decisions/0018-retained-differences.md`.
Workflow and limits: `docs/retained-differences.md`. Verification: `docs/governance/retained-differences-validation.md`.
The shared next-five project tracker is `docs/next-milestone.md`; its tasks remain planned.

## TC024: Difference review (2026-11-09)

Implemented the saved review tasks. Decision: `docs/decisions/0019-difference-review.md`.
Workflow: `docs/difference-review.md`. Verification and limits: `docs/governance/difference-review-validation.md`.
The shared next-five project tracker is `docs/next-milestone.md`; those tasks remain planned.

## TC025: Difference csv (2026-11-10)

Implemented the saved portable review tasks. Decision: `docs/decisions/0020-difference-csv.md`.
Workflow: `docs/difference-csv.md`. Verification and limits: `docs/governance/difference-csv-validation.md`.
The next-five project tracker is `docs/next-milestone.md`; those tasks remain planned.

## TC026: Difference identity (2026-11-11)

Implemented the saved handoff. Decision: `docs/decisions/0021-difference-identity.md`.
Workflow and limitations: `docs/difference-identity.md`. Verification: `docs/governance/difference-identity-validation.md`.
The next five planned tasks are tracked in `docs/next-milestone.md`.

## TC027: Retained identity html (2026-11-12)

Implemented the saved handoff. Decision: `docs/decisions/0022-retained-identity-html.md`.
Workflow and limitations: `docs/retained-identity-html.md`. Verification: `docs/governance/retained-identity-html-validation.md`.
The next five planned tasks are tracked in `docs/next-milestone.md`.

## TC028: Portable retained review (2026-11-13)

Implemented the saved handoff. Decision: `docs/decisions/0023-portable-retained-review.md`.
Workflow and limitations: `docs/portable-retained-review.md`. Verification: `docs/governance/portable-retained-review-validation.md`.
The next five planned tasks are tracked in `docs/next-milestone.md`.

## TC029: Summary bundles (2026-11-15)

Implemented the accepted decision in `docs/decisions/0024-summary-bundles.md`. Evidence: `docs/governance/summary-bundles-validation.md`.
The next five tasks are tracked in `docs/next-milestone.md`.

## TC030: Bundle review (2026-11-15)

Implemented `docs/decisions/0025-bundle-review.md`. Workflow: `docs/bundle-review.md`.
Verification: `docs/governance/bundle-review-validation.md`. Next five tasks: `docs/next-milestone.md`.

## TC031: Bundle identity (2026-11-18)

Implemented `docs/decisions/0026-bundle-identity.md`. Workflow: `docs/bundle-identity.md`.
Evidence: `docs/governance/bundle-identity-validation.md`. Next five tasks: `docs/next-milestone.md`.

## Batch verification receipt contract

The batch CLI emits format counts only. The saved-report schema and offline
checker make that receipt usable by other tools without equating successful
parsing with verification of package, source, identity, or export evidence.
An acceptance regression passes actual batch output to the checker and
covers malformed records, inconsistent totals, and output non-disclosure.

## TC-FORMAT-DIAGNOSTICS: Format diagnostics (2026-12-06)

Decision: `docs/decisions/0027-format-diagnostics.md`. Usage and limitations: `docs/format-diagnostics.md`.
Evidence: `docs/governance/format-diagnostics-validation.md`. Next five planned tasks: `docs/next-milestone.md`.

## TC-SAVED-DIAGNOSTICS: Validate saved format diagnostics

Add `configuration-bundle-verification-diagnostic-check PATH` and a bounded SDK validator for the published diagnostic schema. Keep the two admitted kinds and five error codes. Read at most 4096 bytes plus a sentinel, reject final symlinks/nonregular files, and return fixed validity-only JSON.

Acceptance: Exercise every kind/error pair from the schema through the CLI, including a real emitted diagnostic. Reject arrays, duplicates, unknown fields, unsupported literals, invalid UTF-8, trailing data and oversized records. Preserve input bytes and sanitize failures.

Design: `docs/decisions/0028-saved-format-diagnostics.md`. Evidence: `docs/governance/saved-format-diagnostics-validation.md`.

## Update the pinned runtime and replay identity

The historical maintenance slice selected 49.0.7. The security migration below supersedes that pin.

## TC-SECURITY-MIGRATION: restore the dependency security foundation

Prioritize the failing full-lockfile audit before MCP catalog work or additional
offline evidence features. [ADR 0029](decisions/0029-runtime-security-migration.md)
selects patched Wasmtime 50.0.4, Ed25519 dependencies and affected transitive
patches, a new replay profile, fixed signature compatibility fixtures and a
mandatory CI advisory gate. See [validation](governance/security-migration-validation.md).

The audit checkpoint path now checks full receipt membership in a retained prefix while verifying every appended entry.

## WASI stream isolation

`cargo test --locked --test runtime independent_wasi_stream_limits` exercises
the compiled guest at both output limits, across batch reuse and replay.
Rebuild the guest fixture before running the test.

## Wasmtime 50.0.5 maintenance

Follow ADR 0029 for the December 18 patches. Require an unchanged capability
set, a clean full lockfile audit and explicit rejection of 50.0.4 receipts.
See [runtime upgrade guidance](security.md).

## Runtime identity review

The December 30 review checked 151 distinct evidence paths and traced
REQ-WASI-RUNTIME from ADR 0029 through the 50.0.5 pins to the receipt
replay tests. Keep the next review on January 29. Run
`python -B -m unittest discover -s scripts -p test_governance.py` after
engine updates. The test requires one exact locked version of each engine
crate, equal versions and agreement with the runtime profile. If the profile
declaration changes shape, review the extraction rule alongside it. The
existing strict date check and replay rejection tests still apply.
