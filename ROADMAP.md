# Apex Match paper-trading delivery roadmap

Status date: 2026-11-30. This is a **paper-trading simulator only**; no real-money order routing, brokerage, or live custody.

## Release policy
- [ ] No release or deployment claim without verified evidence, tagged commit, reproducible build, and passing required CI on the exact SHA.
- [ ] Review risk, accounting, and matching changes against invariants and adversarial tests.
- [ ] No merging failing or pending checks; do not bypass branch protection.
- [ ] Never provision paid infrastructure or enable real-money trading without explicit authorization.

## Phase 1 — Baseline, audit, reproducibility
- [x] Repair rate-limiter baseline (#2).
- [x] Reject invalid FFI enum discriminants (#3).
- [x] Confirm Linux, macOS, Windows and C/C++ CI on merged matching fixes (#4).
- [ ] Establish and commit a generated Cargo.lock, run `cargo test --locked` on all CI platforms, audit dependencies and document Rust toolchain.
- [ ] Enable integer overflow checks in optimized release builds (PR #10 pending CI validation); unchecked financial arithmetic must not silently wrap.
- [ ] Audit remaining unsafe/FFI boundaries, benchmarks and public API contracts.
- [x] Remove unsupported latency, throughput, zero-allocation and regulatory-compliance claims from README (#8).

## Phase 2 — Matching correctness, accounting and risk
- [x] Initial FOK/STP correctness fixes (#4).
- [ ] Verify STP interactions with FOK/IOC, partial fills and cancellations using deterministic/property tests.
- [ ] Implement authoritative order lifecycle, unique IDs, cancel/replace and replay-safe sequencing.
- [ ] Add virtual-cash/position reservations and atomic fill settlement; prevent double spending.
- [ ] Validate price bands, max exposure, overflow and order limits, including market orders.

## Phase 3 — Persistence and recovery
- [ ] Versioned, checksummed append-only event log and replay determinism.
- [ ] Atomic snapshots, crash/fault-injection tests and recovery consistency checks.
- [ ] Migrations, retention and backup/restore tests.

## Phase 4 — Service APIs
- [ ] Authenticated and authorized REST API for orders, balances and account state.
- [ ] Sequenced WebSocket market-data and execution streams with reconnect/resync.
- [ ] Rate limits, idempotency keys, input validation and API contract tests.
- [ ] Evaluate FIX simulation gateway; no external brokerage connectivity.

## Phase 5 — Paper-trading product
- [ ] Responsive client trading UI, order entry, virtual wallet and portfolio/P&L.
- [ ] Admin RBAC, audit trails, account controls and operational monitoring.
- [ ] Accessibility, end-to-end browser tests and clear simulated-trading labels.

## Phase 6 — Hardening, deployment and v1.0.0
- [ ] Threat model, dependency/license audit, secret scanning and security regression suite.
- [ ] Stress, soak, deterministic replay and performance benchmarking with documented hardware.
- [ ] Reproducible packaging, observability, rollback and deployment smoke tests.
- [ ] Publish v1.0.0 only after verified deployment, release artifacts and acceptance sign-off.

## Current known limitations
Release-profile integer overflow checks are enabled, but the arithmetic and panic-abort policy still require an adversarial review before service deployment. The repository is an in-memory Rust matching-engine library/CLI, not a deployed paper-trading platform. README performance measurements are not independently verified. An older PR #1 duplicates the merged FFI work and should be reviewed/closed separately. The lockfile is not yet committed; the ignore rule has been removed to allow tracking it. CI currently generates a temporary lockfile on each runner, so dependency resolution is not yet frozen. Download the Linux `cargo-lock-linux` CI artifact, inspect its exact contents, commit it as `Cargo.lock`, then remove the `cargo generate-lockfile` steps and require `--locked` for all CI jobs. Track blockers and actual PR links here as work proceeds.
