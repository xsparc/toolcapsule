# Runtime security migration validation

Baseline: `3f40b34b50a6a49d145c135c9a6e9f130557c625`, reviewed 2026-12-09.
Native evidence follows ADR 0029; the installed OpenSteward plugin's own registry
is not a certification of this repository.

The baseline full `cargo audit --deny warnings` failed with 19 vulnerabilities
(14 Wasmtime, three serde_json, one URL, one curve25519-dalek) and five warnings
(rustix unsoundness plus four yanked crate versions). The patched lockfile has
202 packages and resolves these findings without ignored advisories. Updated
packages are the runtime family, signing dependency family, affected packages
and their required resolution changes; unrelated newer packages remain locked.

Two fixed envelopes in `tests/fixtures` were produced by the pre-migration local
CLI with the public synthetic seed `[7; 32]`. They retain exact signed bytes;
tests verify them and require new signatures to match. Their executable's build
provenance is not independently attested. The independent RFC 8032 section 7.1
vector also fixes the public key and signature. Tests cover mutation, revocation
and host-policy denial; existing domain-separation tests remain active.

The real WASI fixture is rebuilt from `examples/guest.rs`. Standard checks cover
denied filesystem/environment/network/process access, fuel, timer cancellation,
output bounds, fresh state, cache/pool admission, preflight, audit, CLI and MCP.
Replay explicitly rejects 49.0.3 through 49.0.7 and unpatched 50.0.3 profiles.
No intentionally dangerous exploit component is executed.

Local validation passed: fresh `rustc --edition 2024 --target wasm32-wasip2 -O
examples/guest.rs -o target/fixtures/guest.wasm`; `cargo test --locked` (99 tests);
`cargo test --locked --example benchmark` (three tests); `cargo run --locked
--example benchmark -- target/fixtures/guest.wasm --samples 1 --warmup 0`
(correctness smoke only); `cargo fmt --check`; `cargo clippy --all-targets
--locked -- -D warnings`; `cargo audit --deny warnings` (zero findings);
`python -B -m unittest discover -s scripts -p test_governance.py` (four tests);
and `python scripts/check_governance.py --today --strict` (pass, no findings).
The initial RFC fixture had a transcription typo; correcting its fixed hex
length made the full rerun pass. Hosted results are tracked on the Draft PR.

Hosted CI runs the full three-platform matrix and a separate mandatory advisory
job. Worker rebuild/restart and replacement of all prepared handles remain the
integrator's responsibility; this PR does not deploy them.
