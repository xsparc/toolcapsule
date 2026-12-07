# Design history

2026-10-19, TC007: the next-milestone request continues delegated scope selection.
ADR 0003 adds a bounded batch API over one prepared trust/policy snapshot. Fresh
guest state, ordered outcomes and owned cancellation preserve the existing runtime
boundary. See batch-direction.md and batch-validation.md.

2026-10-18: delegated next-scope research selects TC005, a bounded synthetic
preparation/reuse benchmark. ADR 0002 preserves runtime and replay behavior.
See benchmark-direction.md and benchmark-validation.md for rationale and evidence.

This index is derived evidence, not a source of permission. Architecture,
roadmap, and ADRs define the intended design; code and tests demonstrate it.

The initial request authorizes creation of a public MIT repository and an MVP
within three PRs. It does not authorize merging, release, deployment, purchases,
or contacting people. Development is agent-assisted with configured Git identity.

Research was performed on 2026-10-17 from the bootstrap baseline. The cited
direction brief informs initial design choices under the requested conceptual
and implementation scope. Future recommendations remain advisory until accepted.

The installed OpenSteward governance checker requires its own project identity.
ToolCapsule uses a repository-local stdlib-only structural/freshness checker
against its own evidence registry. This adaptation does not claim the upstream
OpenSteward checker passed.

2026-10-19: TC006 requires structural validation to run under normal and
optimized Python execution. Explicit conditional guards preserve the existing
sanitized failure categories; optimization must not bypass schema, path or
traceability checks. Freshness remains optional for the static check and is
enforced by the dated strict gate.

2026-10-22: TC011 adds trusted audit checkpoint verification under delegated scope selection.
See docs/decisions/0007-trusted-audit-checkpoints.md for acceptance and
docs/governance/checkpoint-validation.md for actual checks and limits.

## 2026-10-23: TC012

Signed audit checkpoints extends the merged evidence workflow. See the accepted decision at
`docs/decisions/0008-signed-audit-checkpoints.md` and validation at `docs/governance/signed-checkpoint-validation.md`.

## 2026-10-25: TC013

Package preflight: accepted decision `docs/decisions/0009-package-preflight.md`;
verification record `docs/governance/preflight-validation.md`.

## 2026-10-26: TC015

Explicit signed resource budgets: decision `docs/decisions/0010-signed-resource-budgets.md`;
verification `docs/governance/budget-validation.md`.

## 2026-10-27: TC016

Configuration templates: decision `docs/decisions/0011-configuration-templates.md`; validation `docs/governance/template-validation.md`.

## 2026-10-27: TC017

Offline configuration validation: decision `docs/decisions/0012-configuration-validation.md`; validation `docs/governance/configuration-validation.md`.

## 2026-10-28: TC018

Trust validation and budget-fit reporting: decision `docs/decisions/0013-trust-budget-checks.md`; validation `docs/governance/trust-budget-validation.md`.

## 2026-10-29: TC019

Validation diagnostics and configuration acceptance: decision docs/decisions/0014-validation-diagnostics.md; validation docs/governance/validation-diagnostics-validation.md.

## 2026-10-31: TC020

Configuration contracts: decision `docs/decisions/0015-configuration-contracts.md`; verification `docs/governance/configuration-contracts-validation.md`.

## 2026-11-04: TC021

Retained configuration verification: `docs/decisions/0016-retained-configuration.md`; verification `docs/governance/retained-configuration-validation.md`.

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

## TC-FORMAT-DIAGNOSTICS: Format diagnostics (2026-12-06)

Decision: `docs/decisions/0027-format-diagnostics.md`. Usage and limitations: `docs/format-diagnostics.md`.
Evidence: `docs/governance/format-diagnostics-validation.md`. Next five planned tasks: `docs/next-milestone.md`.

## 2026-12-08: Validate saved format diagnostics

TC-SAVED-DIAGNOSTICS extends the offline workflow. Design: `docs/decisions/0028-saved-format-diagnostics.md`.
Observed checks and limits: `docs/governance/saved-format-diagnostics-validation.md`.
Draft review remains pending; historical evidence is unchanged.
