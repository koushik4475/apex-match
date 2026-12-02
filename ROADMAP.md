# Apex Match paper-trading delivery roadmap

Status date: 2026-12-02. This is a **paper-trading simulator only**; no real-money order routing, brokerage, or live custody.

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
- [x] Merge PR #19 after exact-head cross-platform CI and lockfile comparison passed (run 46759075776, head `794e179ebb7c481deb8dc32720ecf8f73ae3058a`, merge `a2eb3eea6400b96ee360bdac57142503918a7eee`). Canonical Cargo.lock remains outstanding.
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

## Phase 1 verified status and next actions (2026-12-02)
- [x] PR #19 merged with all five jobs passing on exact head `794e179ebb7c481deb8dc32720ecf8f73ae3058a` (Actions run 46759075776). The comparison checker and its ten regression tests are now on `main`.
- [x] PR #18 merged at `aa8d105e34a012e24d054e8b4b287fabe86d250e` after exact-head `c76b32ca275d886dab6c9c2e35346c4df00c9182` passed all five CI jobs (run 46795221031).
- [ ] Retrieve the unmodified `Cargo.lock` from the successful run 46759075776 (Ubuntu artifact 15546647557; Windows 15546707509; macOS 15546670946). Validate that the extracted file is a genuine Cargo-generated v4 TOML lockfile, confirm byte-identical platform artifacts and retain provenance; do not reconstruct it from a hash.
- [ ] Commit that exact lockfile on a focused feature branch, remove both `cargo generate-lockfile` steps in `.github/workflows/ci.yml`, and keep all `cargo ... --locked` checks including C/C++ FFI. Ensure dependency cache keys use the tracked lockfile. Verify fresh exact-head Ubuntu, Windows, macOS, FFI, and lockfile comparison checks before merge.
- [ ] Once the canonical lockfile is committed, update CI artifact comparison to check the tracked lockfile against any retained platform artifacts, or remove redundant generated-artifact checks only after equivalent deterministic coverage is verified.

## Incremental CI cache correction (2026-12-02)
- [x] PR #21 merged at `cf623ff0da64100cb575f5b3b5b9d9c67a527483` after five CI jobs passed (run 46809525660); the fix moves temporary `cargo generate-lockfile` ahead of `actions/cache`: previously `hashFiles('**/Cargo.lock')` was evaluated before the file existed, producing an empty-hash key and potentially reusing dependency caches across changing resolutions. This is an interim correctness fix, **not** a substitute for committing the authentic lockfile. Once tracked, remove generation and keep the cache after checkout.

## Canonical lockfile comparison follow-up (2026-12-02)
- [x] PR #22 merged at `1202ec3c42379d25282cbb6b9977dac11dd42b3c` after all five jobs passed on exact head `a9d945f7728c52f9ff904b3b3e29669a07308a5d` (run 46832362775); 13 verifier tests passed and all platform lockfiles matched. The verifier compares artifacts to a tracked `Cargo.lock` when present. This does not itself commit the canonical lockfile or remove temporary generation.

## Current known limitations
Release-profile integer overflow checks are enabled, but the arithmetic and panic-abort policy still require an adversarial review before service deployment. The repository is an in-memory Rust matching-engine library/CLI, not a deployed paper-trading platform. README performance measurements are not independently verified. Duplicate PR #1 was closed after the merged FFI work was verified. The lockfile is not yet committed; the ignore rule has been removed to allow tracking it. Merged PR #16 uploads generated lockfiles separately from Linux, Windows and macOS. A follow-up PR adds an enforced SHA-256 consistency check across those artifacts; this is diagnostic only and does not replace committing one authentic Cargo.lock. CI currently generates a temporary lockfile on each runner, so dependency resolution is not yet frozen. The Linux `cargo-lock-linux` CI artifact from run 46399421440 was downloaded and inspected (20,191-byte Cargo.lock, lockfile format v4), but has NOT been committed. Commit the unmodified Cargo-generated artifact as `Cargo.lock`, remove all `cargo generate-lockfile` steps, and require `--locked` on every CI build and test. Ensure the PR's exact-head checks pass on all platforms before merging. Track blockers and actual PR links here as work proceeds.

## Tracked-lockfile transition guard (2026-12-02)
- [ ] Merge the focused CI fallback guard only after exact-head cross-platform checks pass: `cargo generate-lockfile` runs **only** when `Cargo.lock` is absent, so a future tracked file cannot be silently regenerated in matrix or FFI jobs. This is an interim guard, **not** completion of reproducibility.
- [ ] Commit the authentic Cargo-generated lockfile, delete both legacy fallback generation steps entirely, and verify all `--locked` commands with the canonical file across all platforms before closing Phase 1.

## Verified lockfile artifact provenance (2026-12-02)
- [x] Retrieved unmodified `Cargo.lock` from exact-head PR #23 run 46850577091: Ubuntu artifact `15588976151` and Windows artifact `15589090919`. Both archives contain a 20,191-byte Cargo-generated v4 lockfile; the extracted bytes are identical (SHA-256 `4b859c3822ee85fe223ff52ef415bc45554c51e2af0896544d2f589fe33423ae`). Parsed successfully as TOML with 88 packages. The ZIP archive hashes differ because archive metadata differs; compare the extracted file, not the ZIP.
- [ ] macOS job in run 46850577091 was cancelled; dependent comparison skipped. Do not merge PR #23 until fresh exact-head CI passes all five jobs, including macOS and comparison.
- [ ] Commit the exact verified lockfile bytes, remove both legacy generation steps, then rerun all five jobs on the new exact head. The verified artifact bytes are not yet tracked in Git and Phase 1 remains incomplete.

## Canonical lockfile implementation (2026-12-02)
- [x] Added the exact 20,191-byte Cargo-generated v4 lockfile from Ubuntu CI artifact 15588976151 (run 46850577091), independently checked against the Windows artifact and SHA-256 `4b859c3822ee85fe223ff52ef415bc45554c51e2af0896544d2f589fe33423ae`. Commit `3a49d7d2116efcf46a33674ba25a2bb0252a37fc` on PR #23's feature branch.
- [x] Removed both temporary `cargo generate-lockfile` fallback steps from matrix and C/C++ FFI CI; retained all `--locked` checks, tracked-lockfile cache key and artifact comparison. Commit `82c71f6256b5814c84621f8c201dae4811945ad7`.
- [ ] Verify exact-head CI for PR #23: Ubuntu, Windows, macOS, C/C++ FFI and lockfile comparison. Do not merge on cancelled, skipped or pending checks. Recheck the tracked file hash on GitHub and inspect the full PR diff.
- [ ] Complete remaining Phase 1 unsafe/FFI/API audit and dependency audit before declaring Phase 1 complete.
