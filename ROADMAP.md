# Apex Match paper-trading delivery roadmap

Status date: 2026-12-01. This is a **paper-trading simulator only**; no real-money order routing, brokerage, or live custody.

## Release policy
- [ ] No release or deployment claim without verified evidence, tagged commit, reproducible build, and passing required CI on the exact SHA.
- [ ] Review risk, accounting, and matching changes against invariants and adversarial tests.
- [ ] No merging failing or pending checks; do not bypass branch protection.
- [ ] Never provision paid infrastructure or enable real-money trading without explicit authorization.

## Phase 1 — Baseline, audit, reproducibility
- [x] Repair rate-limiter baseline (#2).
- [x] Reject invalid FFI enum discriminants (#3).
- [x] Confirm Linux, macOS, Windows and C/C++ CI on merged matching fixes (#4).
- [ ] Establish and commit a generated Cargo.lock, run `cargo test --locked` on all CI platforms, audit dependencies and document Rust toolchain. CI records verbose Rust/Cargo provenance (merged #14). Rust 1.100.1 is pinned in the Phase 1 toolchain PR; dependency resolution remains unfrozen until the generated Cargo.lock is tracked.
- [x] Enable integer overflow checks in optimized release builds (#10); continue auditing arithmetic and panic behavior.
- [ ] Audit remaining unsafe/FFI boundaries, benchmarks and public API contracts.
- [ ] Validate and merge PR #19: deterministic regression tests for the CI lockfile artifact comparator (missing, divergent, malformed, identical); canonical Cargo.lock remains outstanding.
- [x] Remove unsupported latency, throughput, zero-allocation and regulatory-compliance claims from README (#8).

## Phase 2 — Matching correctness, accounting and risk
- [x] Initial FOK/STP correctness fixes (#4).
- [ ] Verify STP interactions with FOK/IOC, partial fills and cancellations using deterministic/property tests.
- [ ] Implement authoritative order lifecycle, unique IDs, cancel/replace and replay-safe sequencing.
- [ ] Add virtual-cash/position reservations and atomic fill settlement; prevent double spending.
- [ ] Validate price bands, max exposure, overflow and order limits, including market orders. Credit-limit notional/turnover overflow regression fixed in #11; market-order zero-price credit/margin bypass fixed in merged #13. Market-order exposure collars and atomic reservations remain outstanding.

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

## Phase 1 active pull requests (2026-12-02)
- [ ] PR #19: cross-platform lockfile checker and regression tests. CI run 46736888240 passed Ubuntu, Windows, macOS and FFI but failed comparison because `actions/checkout` cleaned downloaded artifacts. Commit 2dd09afa moves checkout before artifact download; verify fresh exact-head CI before review/merge.
- [ ] PR #18: nightly health workflow; separate from lockfile validation and still unmerged.
- [ ] Commit one authentic generated `Cargo.lock` and replace temporary lockfile generation with strictly locked commands in a subsequent focused change.

## Current known limitations
Release-profile integer overflow checks are enabled, but the arithmetic and panic-abort policy still require an adversarial review before service deployment. The repository is an in-memory Rust matching-engine library/CLI, not a deployed paper-trading platform. README performance measurements are not independently verified. Duplicate PR #1 was closed after the merged FFI work was verified. The lockfile is not yet committed; the ignore rule has been removed to allow tracking it. Merged PR #16 uploads generated lockfiles separately from Linux, Windows and macOS. A follow-up PR adds an enforced SHA-256 consistency check across those artifacts; this is diagnostic only and does not replace committing one authentic Cargo.lock. CI currently generates a temporary lockfile on each runner, so dependency resolution is not yet frozen. The Linux `cargo-lock-linux` CI artifact from run 46399421440 was downloaded and inspected (20,191-byte Cargo.lock, lockfile format v4), but has NOT been committed. Commit the unmodified Cargo-generated artifact as `Cargo.lock`, remove all `cargo generate-lockfile` steps, and require `--locked` on every CI build and test. Ensure the PR's exact-head checks pass on all platforms before merging. Track blockers and actual PR links here as work proceeds.
