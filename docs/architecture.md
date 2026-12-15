# Architecture

ToolCapsule is an embeddable Rust library with thin CLI and MCP adapters.
The initial contract is a WASI 0.2 command: UTF-8 input on stdin, bounded stdout
and stderr, and an exit result. Wasmtime is pinned to stable 50.0.4 in the
execution slice. WASI 0.3 async integration is a subsequent compatibility slice.

## Trust and execution boundaries

1. The operator supplies a trust store, tool allowlist, and maximum budgets.
2. A bounded envelope carries exact manifest bytes and an Ed25519 signature
   over a domain prefix and those bytes. The manifest binds the component SHA-256.
3. Verification precedes compilation. Unknown fields, unsupported ABI versions,
   unsupported capabilities, and requests exceeding host policy fail closed.
4. A prepared component retains its verified bytes and compiled code. Each
   invocation gets a fresh store, WASI context, memory, fuel, and captured I/O.
5. Execution produces a structured result. Audit records contain digests and
   outcomes, never raw inputs, outputs, secrets, or host paths.
6. Replay re-executes with the supplied input and fixture seed, checking identity,
   engine profile, outcome, fuel, and output digests against recorded evidence.

The MVP capability profile explicitly declares filesystem, network, secrets,
subprocess, clocks, and randomness. Only empty host grants, fixed clocks, and
seeded randomness are admitted. Deterministic random bytes are unsuitable for
cryptography. Packages must opt into this profile in their signed manifest.

## Interoperability and scaling

An optional shared `ExecutionPool` applies a process-local ceiling across tools and
batches. Its clones share nonblocking admission and reject overload with Busy.
Batch tasks retain reservations through cancellation cleanup. See ADR 0004 and
docs/pool.md; authentication and process memory limits remain external.

The bounded batch API reuses one prepared object with at most 16 active invocations
and returns ordered results for up to 64 inputs. Aggregate input and retained-output
admission precedes execution. Limits are per batch, not global quotas; external
worker memory limits remain necessary. See docs/batch.md and ADR 0003.

JSON contracts are versioned and language-neutral. MCP stdio exposes verified
tools to agent clients without embedding an agent framework. The library is the
integration point for SaaS queue workers. A worker may reuse prepared code while
creating fresh state for each invocation. No global mutable tenant trust store,
disk cache, or implicit package download exists.

Prepared tools capture a trust/policy snapshot. The service must replace prepared
instances after revoking a signer or changing tenant policy; no background trust
refresh occurs in the execution library.

SaaS integrators must authenticate callers before selecting tenant-specific
trust and policy, bound queue length and parallelism, isolate workers in OS
processes/containers, and export audit records to durable tenant-specific
storage. This MVP does not provide HTTP authentication, billing, remote package
fetching, or a hosted control plane. One MCP process serves one configured tool.
Multiple stateless processes scale independently; no database is required.

The component byte cap bounds intake, not JIT CPU/RSS. Fuel bounds guest
computation, memory limits bound guest linear memory, and an async deadline
bounds guest execution including blocked host calls. Compilation and total
process memory need external worker limits. Public multi-tenant deployment is
not claimed.

## Portability and performance

ADR 0005 adds an optional process-local preparation LRU. Every lookup verifies
the supplied package against current trust and policy before reuse. Entry and
source-byte budgets bound cache-owned retention; JIT memory and external handles
remain host responsibilities. See docs/cache.md.

Rust and Wasmtime support Windows, Linux, and macOS. CI exercises all three.
Only source Wasm components are accepted; native serialized code is never
deserialized. Prepared code reuse avoids repeated compilation; guest state is
never reused. Engine upgrades require replay-profile changes and regression
tests. Performance claims require measured workloads; no throughput SLA is set.
The synthetic benchmark in docs/benchmark.md measures verification, preparation
and fresh-state invocation separately, without changing the runtime profile.

## Trusted audit checkpoints

ADR 0007 adds explicit checkpoint export and retained-prefix verification over the
existing chain encoding. Verification checks every entry and optionally requires
an exact head. Checkpoint custody is external; see [audit checkpoints](audit-checkpoints.md).

Checkpoint authentication is an optional evidence layer outside guest execution.
The versioned signed envelope uses domain-separated Ed25519 over exact checkpoint
JSON, host-selected public keys and bounded strict decoding. See
[ADR 0008](decisions/0008-signed-audit-checkpoints.md).

## Package preflight

ADR 0009 exposes existing preparation as a read-only compatibility check after
signature/digest/policy admission. Compilation and interface checks precede any
store creation or guest execution. Reports are descriptive, not authorization
for a later run. See [preflight](preflight.md).

ADR 0010 lets package authors supply the existing closed Limits contract through
pack --limits. Shape validation is independent of operator admission; signed
requested budgets cannot override host policy. See [resource budgets](resource-budgets.md).

### Configuration templates

Add `limits-template` for the existing validated default Limits contract and `policy-template [--limits limits.json]` for a host policy with an empty tool allowlist. Both print JSON by default or exclusively create `--out` files. Custom limits are bounded to 4096 bytes and validated before output. No keys, trust stores or guest execution are involved. See `docs/decisions/0011-configuration-templates.md` for acceptance and limits.

### Offline configuration validation

Add read-only `limits-check --limits` and `policy-check --policy` commands. Limits input is capped at 4096 bytes and policy input at 64 KiB, with strict existing JSON parsing. Limits reuse Limits::validate. Policy::validate checks valid maximum budgets, a positive component cap, valid manifest tool names and unique allowlist entries; an empty allowlist remains valid. Return fixed version-1 JSON summaries without input values or paths. Validation does not load trust or signing keys, compile or execute code, or modify files. See `docs/decisions/0012-configuration-validation.md` for acceptance and limits.

### Trust validation and budget-fit reporting

Implement the two TC018 handoff tasks. `trust-check --trust` reads at most 64 KiB and validates a JSON object of 1–64-byte key IDs and hex-encoded 32-byte Ed25519 public keys. A custom Serde map visitor rejects duplicate decoded IDs; trailing data, malformed keys and weak points are rejected. Empty stores pass and report deny-all. `budget-fit --limits --policy` validates both inputs and reports fixed field names exceeding host maxima, sharing the runtime upper-bound comparisons. Inputs and trust files are never rewritten; summaries omit key material, IDs and paths. See `docs/decisions/0013-trust-budget-checks.md` for acceptance and limits.

## Validation diagnostics and configuration acceptance

Add --json-errors to the four existing checks and a temporary synthetic configuration workflow tested by the current CI matrix.
See [TC019 decision](decisions/0014-validation-diagnostics.md) for compatibility, acceptance and limits.

## Configuration contracts

TC020 adds bounded offline contracts and verification without changing runtime
execution authority. See the [accepted decision](decisions/0015-configuration-contracts.md) and its explicit evidence limits.

## Retained configuration verification

TC021 validates retained evidence and compares it with explicit sources without
execution. See [the accepted decision](decisions/0016-retained-configuration.md).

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

## Validate saved format diagnostics

Add `configuration-bundle-verification-diagnostic-check PATH` and a bounded SDK validator for the published diagnostic schema. Keep the two admitted kinds and five error codes. Read at most 4096 bytes plus a sentinel, reject final symlinks/nonregular files, and return fixed validity-only JSON.

See `docs/decisions/0028-saved-format-diagnostics.md` for the evidence boundary.

## Update the pinned runtime and replay identity

Use Wasmtime and wasmtime-wasi 50.0.4 for WASI 0.2 execution. The runtime profile includes the engine version. Workers must be rebuilt and restarted before they use the patched engine. Keep earlier receipts as historical records. A worker running 50.0.4 rejects replay under a different profile. ADR 0029 records the engine and Ed25519 dependency migration; package and checkpoint wire formats remain unchanged, but embedding code uses ed25519-dalek 3.x key types.

## Independent output limits and replay

The signed `output_bytes` limit applies separately to each invocation's stdout
and stderr. Budget for both streams when sizing concurrent batches. The WASI
fixture fills both pipes, attempts one extra byte on each in separate jobs,
and runs a failing command alongside a fresh invocation. A guest may ignore
write errors. A successful outcome alone does not prove complete output.
Replay checks both digests even when stdout is unchanged.
