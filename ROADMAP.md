# Apex Match paper-trading delivery roadmap

Status date: 2026-12-04. This is a **paper-trading simulator only**; no real-money order routing, brokerage, or live custody.

## Release policy
- [ ] No release or deployment claim without verified evidence, tagged commit, reproducible build, and passing required CI on the exact SHA.
- [ ] Review risk, accounting, and matching changes against invariants and adversarial tests.
- [ ] No merging failing or pending checks; do not bypass branch protection.
- [ ] Never provision paid infrastructure or enable real-money trading without explicit authorization.

## Phase 1 — Baseline, audit, reproducibility
- [x] Repair rate-limiter baseline (#2).
- [x] Reject invalid FFI enum discriminants (#3).
- [x] Confirm Linux, macOS, Windows and C/C++ CI on merged matching fixes (#4).
- [ ] Merge canonical Cargo.lock (#23) after exact-head cross-platform `--locked` CI, audit dependencies and document Rust toolchain. CI records verbose Rust/Cargo provenance (merged #14). Rust 1.100.1 is pinned in the Phase 1 toolchain PR; the canonical Cargo.lock is tracked on PR #23, pending exact-head CI and merge.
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
- [x] Retrieved and verified a later authentic Cargo-generated lockfile from run 46850577091; see artifact provenance below.
- [x] Committed verified Cargo.lock and removed generation steps on PR #23; merge is gated on exact-head CI.
- [x] CI comparison checks the tracked canonical lockfile against platform artifacts (merged #22).

## Incremental CI cache correction (2026-12-02)
- [x] PR #21 merged at `cf623ff0da64100cb575f5b3b5b9d9c67a527483` after five CI jobs passed (run 46809525660); the fix moves temporary `cargo generate-lockfile` ahead of `actions/cache`: previously `hashFiles('**/Cargo.lock')` was evaluated before the file existed, producing an empty-hash key and potentially reusing dependency caches across changing resolutions. This is an interim correctness fix, **not** a substitute for committing the authentic lockfile. Once tracked, remove generation and keep the cache after checkout.

## Canonical lockfile comparison follow-up (2026-12-02)
- [x] PR #22 merged at `1202ec3c42379d25282cbb6b9977dac11dd42b3c` after all five jobs passed on exact head `a9d945f7728c52f9ff904b3b3e29669a07308a5d` (run 46832362775); 13 verifier tests passed and all platform lockfiles matched. The verifier compares artifacts to a tracked `Cargo.lock` when present. This does not itself commit the canonical lockfile or remove temporary generation.

## Current known limitations
Release-profile integer overflow checks are enabled, but the arithmetic and panic-abort policy still require an adversarial review before service deployment. The repository is an in-memory Rust matching-engine library/CLI, not a deployed paper-trading platform. README performance measurements are not independently verified. Duplicate PR #1 was closed after the merged FFI work was verified. The canonical lockfile is committed on PR #23, but not yet merged to main. Merged PR #16 uploads generated lockfiles separately from Linux, Windows and macOS. A follow-up PR adds an enforced SHA-256 consistency check across those artifacts; this is diagnostic only and does not replace committing one authentic Cargo.lock. PR #23 removes temporary generation and requires the tracked lockfile; pending merge. The Linux `cargo-lock-linux` CI artifact from run 46399421440 was downloaded and inspected (20,191-byte Cargo.lock, lockfile format v4), but has NOT been committed. PR #23 implements these changes, pending exact-head validation. Ensure the PR's exact-head checks pass on all platforms before merging. Track blockers and actual PR links here as work proceeds.

## Tracked-lockfile transition guard (2026-12-02)
- [ ] Merge PR #23 only after exact-head cross-platform checks pass; its final implementation removes both fallback generation steps.
- [x] Commit the authentic lockfile and delete both legacy generation steps on PR #23. Cross-platform CI and merge remain pending.

## Verified lockfile artifact provenance (2026-12-02)
- [x] Retrieved unmodified `Cargo.lock` from exact-head PR #23 run 46850577091: Ubuntu artifact `15588976151` and Windows artifact `15589090919`. Both archives contain a 20,191-byte Cargo-generated v4 lockfile; the extracted bytes are identical (SHA-256 `4b859c3822ee85fe223ff52ef415bc45554c51e2af0896544d2f589fe33423ae`). Parsed successfully as TOML with 88 packages. The ZIP archive hashes differ because archive metadata differs; compare the extracted file, not the ZIP.
- [ ] macOS job in run 46850577091 was cancelled; dependent comparison skipped. Do not merge PR #23 until fresh exact-head CI passes all five jobs, including macOS and comparison.
- [x] Commit the exact verified lockfile bytes and remove both generation steps on PR #23; all five exact-head jobs still require verification before merge.

## Canonical lockfile implementation (2026-12-02)
- [x] Added the exact 20,191-byte Cargo-generated v4 lockfile from Ubuntu CI artifact 15588976151 (run 46850577091), independently checked against the Windows artifact and SHA-256 `4b859c3822ee85fe223ff52ef415bc45554c51e2af0896544d2f589fe33423ae`. Commit `3a49d7d2116efcf46a33674ba25a2bb0252a37fc` on PR #23's feature branch.
- [x] Removed both temporary `cargo generate-lockfile` fallback steps from matrix and C/C++ FFI CI; retained all `--locked` checks, tracked-lockfile cache key and artifact comparison. Commit `82c71f6256b5814c84621f8c201dae4811945ad7`.
- [ ] Verify exact-head CI for PR #23: Ubuntu, Windows, macOS, C/C++ FFI and lockfile comparison. Do not merge on cancelled, skipped or pending checks. Recheck the tracked file hash on GitHub and inspect the full PR diff.
- [ ] Complete remaining Phase 1 unsafe/FFI/API audit and dependency audit before declaring Phase 1 complete.

## Current merge gate (2026-12-02)
- [x] PR #23 head `7c7d9bad4f24d6ceea740324cdbd44e6a1e36872` contains tracked lockfile and no generation steps; `main` remains `1202ec3c42379d25282cbb6b9977dac11dd42b3c` at inspection.
- [ ] No GitHub Actions `pull_request` or `push` run was returned for that exact head at inspection. Do not interpret an absent run as a pass; inspect newly triggered checks and their logs on the new head before considering merge.
- [ ] Finish dependency and FFI/API audit; do not declare Phase 1 complete merely from lockfile CI.

## Phase 1 integration checkpoint (2026-12-03)
- [x] PR #23 merged as commit `2be31fd5f7d067e27d238f216f7920d6667ce604` after all five exact-head CI jobs passed on `fcefb9a0e6b073cbc39df39bdb4654b6e8369c43` (Actions run 47018780110): Ubuntu, Windows, macOS, C/C++ FFI and canonical lockfile comparison.
- [x] Canonical Cargo.lock is now tracked on main; CI checks it without regenerating it, uses locked builds, and enforces LF line endings on Windows.
- [ ] Rebase/update PR #24 (FFI poll-count saturation) against the post-#23 main and revalidate the integrated tree. Its earlier five-job pass on `a311b2aca42a4b50152846d660384cfeb43c81f2` predates PR #23's merge and is not integration evidence.
- [ ] Complete Phase 1 dependency, unsafe/FFI and public API contract audits; update historical pending notes above rather than interpreting them as current blockers.
- [ ] Do not start Phase 2 integration until the Phase 1 exit criteria are reviewed and recorded.

## Phase 1 FFI audit checkpoint (2026-12-03)
- [x] PR #26 merged as `715b20ac1dded88a11427096fc1c22b17b2889a8` after all five exact-head checks passed on `35aeea89200f77c47d19c1adec1937266f33feb4` (Actions run 47049906283); event-count saturation is now on main.
- [ ] PR #27 corrects a discovered public C header ABI mismatch: `apex_order_t` used C enum fields where Rust `ApexOrderC` uses `u8`. Require C/C++ compile-time layout assertions, exact-head CI, review and merge before closing this finding.
- [ ] Continue auditing C/Rust ABI for other public structs and functions, including pointer ownership, panic behavior and layout; verify real C-to-Rust submit-order integration tests.
- [ ] Complete dependency/license audit and reconcile older historical pending notes before marking Phase 1 complete.

## Phase 1 ABI compile verification (2026-12-03)
- [x] PR #27 merged as `6f05e0e696ff671b18dbe5639fabd52766651747` after all five checks passed on `b57f9a8f1c9eb78fc8889eadad458469e1d45e15` (run 47057276259).
- [ ] Compile public C header under C11 and C++20 in CI, asserting order and L2 struct sizes/offsets; this PR adds dedicated CMake object targets. Require exact-head CI before merging.
- [ ] Add real linked C-to-Rust submit/cancel/poll integration tests; compilation alone cannot verify runtime FFI semantics.
- [ ] Audit public fill/execution-report enum layout, panic boundaries, dependency licenses, and reconcile historical stale checklist entries.

## Phase 1 current integration gate (2026-12-04)

This checkpoint supersedes earlier *pending* statements about PRs #23, #27, #28, #30, and #31; retain historical entries above as an audit trail.

- [x] PR #23 merged at `2be31fd5f7d067e27d238f216f7920d6667ce604`; tracked Cargo.lock and locked cross-platform checks are on main.
- [x] PR #27 merged at `6f05e0e696ff671b18dbe5639fabd52766651747`; public C order ABI mismatch addressed.
- [x] PR #28 merged at `0d27123505fbdfc7ac0f5269c50c2478f763bb90`; C11/C++20 public-header compile checks are on main.
- [x] PR #30 merged at `230027c72d684aca2884229365fa71785a0f1c36`; independently linked native C-to-Rust runtime smoke test is in CI.
- [x] PR #31 merged at `24368e79794a412217e7bbe75a1469aa2c89cc96`; native C invalid-discriminant and null L2 pointer checks are on main.
- [ ] PR #29 remains open/draft at `7cc05dc76b66f4cc26b574532e123071d71e6b36`; Rust-side exported ABI lifecycle/null-pointer regression tests require integration with current main, review, and passing exact-head CI. Run 47085292588: Ubuntu/Windows/C/C++ passed, macOS cancelled, lockfile comparison skipped.
- [ ] PR #32 remains open/draft; linked native C engine-isolation tests assert both books before cancellation, independent cancellations and survivor-handle lifecycle after peer destruction. New head `ee1a647464a1e696aaa92705509805b460fdaecd` requires exact-head CI and review. Previous head `84330ee0535108ab0ac80cc20e523f6c68552f98` run 47227009104: Ubuntu/Windows/C/C++ passed, macOS cancelled, lockfile comparison skipped; targeted macOS rerun requested, but this cannot validate the new head. Cancelled macOS logs returned BlobNotFound; cause remains unverified.
- [ ] Audit panic propagation across exported C ABI functions, ownership and lifetime contracts, public fill/execution-report layouts, dependencies and licenses. Add executable tests for each confirmed risk rather than assuming header compilation establishes runtime safety.
- [ ] Verify all required Phase 1 exit criteria against integrated main, with exact commit/run evidence, before starting Phase 2. No deployment or v1.0.0 claim is justified.

## Phase 1 CI investigation (2026-12-04)
- [ ] PR #33 exact head `a6c8d93a4ab77b2c9db2cdb53643793bae7c9fb5` run 47227021479: Ubuntu, Windows and C/C++ FFI passed; macOS cancelled; lockfile comparison skipped. Requested targeted macOS rerun; do not treat the prior partial result as a passing gate. Updating this roadmap creates a new head that must itself pass fresh CI.
- [ ] PR #29 run 47085292588 remains incomplete for exact head `7cc05dc76b66f4cc26b574532e123071d71e6b36`: macOS cancelled and comparison skipped. Reconcile its tests with merged native C coverage before deciding whether to update or close it.

## Phase 1 PR #29 integration refresh (2026-12-04)
- [x] PR #32 merged as `60901eb22726598f07ea1e70d5d79e478c9036bc`; native C engine-isolation tests are on main.
- [ ] PR #29 branch reconciled with the above main by a two-parent integration commit preserving Rust-side FFI null-pointer and lifecycle regression tests. Require five passing exact-head CI jobs, code review, and mergeability before merge.
- [ ] Panic containment, pointer ownership/lifetime and dependency/license audits remain open; do not interpret smoke tests as proof of general FFI safety.

## Phase 1 checkpoint — 2026-12-04 (FFI panic boundaries)
- [x] PR #34 merged at `39a6c1553ea25cafe7e1bf8f4ad8d10602c8f593` after all five checks passed on exact head `6ec527f565bf203641003f57b6e5c80d2b7fdab3` (Actions run 47280970067). Ordinary Rust panics are caught at exported C ABI entry points; this does **not** establish safe recovery after a panic or protection against invalid non-null pointers.
- [ ] Verify the separate snapshot-output regression on its exact head and merge only after review and all five CI jobs pass.
- [ ] Audit FFI pointer aliasing/lifetimes and panic recovery policy; complete dependency/license audit before closing Phase 1.

## Phase 1 release panic-policy audit (2026-12-04)
- [x] PR #35 merged as `4b0d6f37f73136c846471e1dfceee269f8ee5c57` after all five exact-head jobs passed on `f95d42d12952adbca3a54a6d75adc61c472c8c73` (Actions run 47289102051); snapshot null-engine output preservation is covered.
- [ ] Resolve a critical production-contract mismatch: `src/ffi.rs` catches unwind panics, but `Cargo.toml` configures `[profile.release] panic = "abort"`, so release panics terminate the process and cannot return `-3`. The public header now explicitly warns of this. Evaluate a deliberate release panic strategy and fault-injection tests before declaring FFI panic safety or deployment readiness; do not change panic strategy without reviewing performance, invariants and error recovery.
- [ ] Complete dependency/license audit and pointer aliasing/lifetime review before Phase 1 exit.

## Phase 1 snapshot buffer hygiene (2026-12-04)
- [x] PR #36 merged as `d6ce74f7c489ceb50ee8d62a757b19f25d548023` after all five checks passed on exact head `b59acd7d0b2b1752f59210be4995e1ca887e1379` (Actions run 47296725759); the release panic-abort limitation is documented, **not fixed**.
- [ ] Validate the new FFI snapshot unused-level zeroing regression on Linux, Windows, macOS and native C/C++ checks, then review and merge only after exact-head CI passes.
- [ ] Complete FFI pointer ownership/aliasing audit, dependency/license audit and release panic strategy before Phase 1 exit.

## Phase 1 ABI layout regression checkpoint (2026-12-04)
- [x] PR #37 merged as `01f5883919b56bc23406ccc1ef9b6390cb5f31ff` after all five jobs passed on exact head `ab86090dc2871363e38a4397fac13d759fc18b88` (Actions run 47315750498); unused L2 levels are cleared on successful snapshots.
- [ ] Validate Rust-side `repr(C)` size, alignment and offset assertions against the existing C11/C++20 header checks on all CI platforms; merge only after exact-head CI and review.
- [ ] Resolve remaining pointer ownership/aliasing, release panic-abort policy, and dependency/license audit before Phase 1 exit.

## Phase 1 ABI and snapshot regression checkpoint (2026-12-04)
- [x] PR #38 merged as `1be78ee06557ecbf485b8b58c565fb42f0366e08` after five exact-head CI checks passed on `d0c479d886fd06affe81bcfff93f763df23b5664` (Actions run 47333271748); Rust-side ABI layout assertions are on main.
- [ ] Validate missing-symbol snapshot failure leaves the entire caller buffer unchanged, on Linux, Windows, macOS and native C/C++ CI before merging the follow-up regression PR.
- [ ] Finish FFI pointer ownership/aliasing audit, dependency/license audit and release panic-abort strategy; Phase 1 exit remains blocked.

## Phase 1 FFI pointer-contract audit (2026-12-05)
- [x] Reviewed public C header and Rust FFI entry points for raw-pointer preconditions. Clarified live-handle identity, alignment, initialization, output/engine non-overlap, and serialized access in `include/apex_match.h` (this PR).
- [ ] Validate the revised contract against C/C++ header builds and cross-platform CI on the exact PR head before merging.
- [ ] Review remaining FFI aliasing and handle-lifetime risks; documentation cannot make forged or concurrently accessed raw pointers safe. Consider a synchronized opaque-handle API only as a separately reviewed design change.
- [ ] Audit locked dependencies/licenses and release panic-abort behavior before closing Phase 1.
- [ ] Main push CI after PR #39 merge: run 47407477222 had Ubuntu, Windows and native C passing, macOS cancelled, lockfile comparison skipped; targeted macOS rerun requested on 2026-12-05. Do not treat this main run as green until all five checks pass.

## Phase 1 FFI contract follow-up (2026-12-05)
- [x] PR #40 merged at `a898f6f1cc1758a950bd5c2bc392024b636633b5` after five exact-head checks passed for `154489bbb32c9e5cfac251fed551b543b5a0d39e` (Actions run 47446291238); C ABI pointer and allocation-failure contract clarified.
- [ ] PR #41 aligns Rust `# Safety` documentation with the merged C header; merge only after exact-head cross-platform and native ABI CI passes.
- [ ] Audit actual raw-pointer safety and lifecycle, dependency licenses and advisories, and release panic-abort behavior before Phase 1 exit. Documentation alone does not eliminate UB from invalid caller pointers.

## Phase 1 release-profile policy guard (2026-12-05)
- [x] PR #41 merged as `ca11c641e38f7516fc0d1db08bbd4e4db7641703`; post-merge push run 47460605206 passed all five jobs (Ubuntu, Windows, macOS, native C/C++ FFI, canonical lockfile).
- [ ] Integrate the release-profile regression guard after exact-head CI and review. `scripts/test_release_profile_policy.py` verifies Cargo release `panic = "abort"`, `overflow-checks = true`, and absence of an unreviewed inherited release profile; CI runs it on each OS before optimized regression tests.
- [ ] These configuration tests do not prove FFI unwind safety, memory safety, dependency-license compliance, or recovery after abort. Audit those separately, including locked transitive dependencies and advisory findings, before Phase 1 exit.

## Phase 1 dependency source integrity (2026-12-05)
- [x] PR #42 merged at `66334ec6adb8785551440d53ce90656f0a944754`; post-merge Actions run 47473091810 passed Ubuntu, Windows, macOS, native C/C++ FFI, and canonical lockfile comparison.
- [ ] Integrate `scripts/test_lockfile_source_integrity.py` after exact-head CI. It rejects unexpected local packages, non-crates.io sources, duplicate package identities, invalid checksums and lockfile version drift; CI executes it on all three OSes.
- [ ] Run a separate complete dependency-license and vulnerability-advisory audit (including transitive crates). A pinned checksum is **not** a security or license approval. Audit FFI pointer safety and runtime panic boundaries before Phase 1 exit.

## Phase 1 lockfile malformed-entry hardening (2026-12-05)
- [x] PR #43 merged as `3b4bebe1e22fa400be3ba7e99385217e0cd6cce9` after all five jobs passed for exact head `74cdee6f70413baf61a164833e2d77bb7869b9de` (Actions run 47478674855); seven lockfile-source tests passed on Ubuntu.
- [ ] Validate the follow-up regression for non-table Cargo.lock package entries across all required CI jobs before merging. This makes malformed input fail with a stable validation error rather than an accidental AttributeError.
- [ ] Complete transitive dependency license/advisory audit, FFI pointer safety review and runtime panic-boundary verification before Phase 1 exit.

## Phase 1 malformed dependency source hardening (2026-12-05)
- [x] PR #44 merged at `194d01510ed58f66523299cb7a2285f3faa5fd62` after all five checks passed on head `bfe10593e6b71610c30e842030ec4cd54a3fe8f8` (Actions run 47484031209). Ubuntu ran eight lockfile-integrity tests; platform lockfiles were byte-identical.
- [ ] Validate and merge non-string `source` rejection regression. Previously list/map source values could cause an incidental unhashable-type TypeError while forming the duplicate-detection key; reject explicitly before hashing.
- [ ] Finish transitive license/advisory audit, FFI safety and panic-boundary audit before Phase 1 exit.


## Phase 1 GitHub Actions runtime maintenance (2026-12-05)
- [x] PR #45 merged at `335922236d4ab5c264e1540a8f871119cea5a63d` after all five checks passed on exact head `c918c4f43bc5163bfc4d8427fa7d907f64d8e406` (Actions run 47488586149). The lockfile validator rejects non-string source values deterministically.
- [ ] Validate Node.js 24-compatible GitHub Actions major-version upgrades (checkout/cache/upload-artifact/download-artifact to v5) on Ubuntu, Windows, macOS, C FFI and lockfile comparison before merging. Existing CI logs warn that Node.js 20 actions are deprecated.
- [ ] Finish transitive dependency license/advisory audit, deeper FFI pointer safety and runtime panic-boundary verification before Phase 1 exit.

## Phase 1 CI checkpoint (2026-12-05)
- [x] PR #46 merged at `539f64e5cbb8693a6e1e430bbbd8d4ab957cd712` after all five checks passed for exact head `e5c2f98a4dc36d4ba4b4108f293580a4b71fc197` (Actions run 47493785572). Residual Node.js 20 deprecation warnings still appear for artifact actions despite v5; investigate upstream runtime metadata before declaring warning eliminated.
- [ ] Validate malformed top-level Cargo.lock table rejection and its regression test on all five CI jobs before merge.
- [ ] Complete dependency-license/advisory, unsafe FFI, and runtime panic-boundary audits before Phase 1 exit.

## Phase 1 lockfile version-type checkpoint (2026-12-05)
- [x] PR #47 merged at `d7306d6d7cb873469b06aef27a87a3042536ca35` after all five jobs passed on exact head `3758b109bb61d861065ebbb647fafa19b144cb37` (Actions run 47498885136); the lockfile root-type regression is on main.
- [ ] Require an exact integer Cargo.lock version of 4: Python equality previously accepted a floating-point `4.0` as version 4. Validate new regression cases and merge only after all five exact-head checks pass.
- [ ] Complete transitive dependency license/advisory audit, unsafe FFI review and runtime panic-boundary verification before Phase 1 exit. Historical pending items above are not current merge gates.


## Phase 1 FFI discriminant audit checkpoint (2026-12-05)
- [x] PR #48 merged at `a4be114c303720d0bc3d0699094892fc29794f52` after all five jobs passed for exact head `d05d5e085ecc937ac92348d7f75d17d21d2b7d09` (Actions run 47503943806). Lockfile format version must be exactly an integer 4.
- [ ] Exhaustively test every invalid `u8` discriminant in the four C order fields, verifying `-1` and no engine order processing; merge only after exact-head CI and review.
- [ ] Phase 1 exit remains blocked on transitive license/advisory review, unsafe FFI pointer/lifetime audit and runtime panic-boundary verification. No Phase 2+ or v1.0.0 completion claim.


## Phase 1 FFI live-book rejection checkpoint (2026-12-05)
- [x] PR #49 merged at `cfbb9de7eccd0b8a7c6237ef634a42e090960418` after all five exact-head checks passed for `1c35a024837cd26763ec117d78425d02360ce7a1` (Actions run 47509416454). Invalid discriminants are exhaustively tested on an empty engine.
- [ ] Verify invalid C order discriminants also preserve a populated resting book, sequence and processed-order metrics; run all five exact-head CI jobs before merging.
- [ ] Phase 1 exit still requires dependency license/advisory review, unsafe FFI pointer/lifetime audit and runtime panic-boundary verification. No live trading or deployment is authorized.

## Phase 1 snapshot-buffer regression checkpoint (2026-12-05)
- [x] PR #50 merged at `4f6a7a1187ca53092155c9f931a1b72608293377`; post-merge `main` CI run [47524981898](https://github.com/koushik4475/apex-match/actions/runs/47524981898) passed all five jobs on that exact SHA.
- [ ] Validate the new regression that reuses an L2 caller buffer after canceling its final resting order. It must clear previously populated bid levels and preserve zero counts. Require five passing exact-head CI jobs before merging this follow-up.
- [ ] Complete transitive dependency-license/advisory audit, remaining unsafe pointer/lifetime and panic-boundary review, and public API contract audit before closing Phase 1. Earlier pending PR references are historical; use current GitHub state for merge decisions.

## Phase 1 two-sided L2 buffer regression checkpoint (2026-12-05)
- [x] PR #51 merged as `6bbd6e64eb09aab599a04c3629df7daac52dffa3` after all five exact-head jobs passed for `69321dcecbaf39a93152841ef1a2814659a82bb7` (Actions run [47530611857](https://github.com/koushik4475/apex-match/actions/runs/47530611857)); lockfile tests passed (15) and all three platform lockfiles matched.
- [ ] Validate the follow-up FFI regression for a reused caller-owned L2 snapshot buffer when the final *ask* is cancelled, complementing the merged bid-side regression. Require all five exact-head CI jobs and code review before merge.
- [ ] Phase 1 remains open pending transitive dependency-license and advisory auditing, unsafe FFI pointer/lifetime and panic-boundary review, and API contract validation. Never infer memory safety from tests using valid pointers; forged/dangling handles remain outside the safe C ABI contract.

## Phase 1 native C ABI follow-up (2026-12-05)
- [x] PR #52 merged at `19ea3f5ef891630fa72fa99387707fc7f2029ad9` after all five jobs passed on exact head `226f9225f072fa127984a428f27936303b72c85f` (Actions [47535963788](https://github.com/koushik4475/apex-match/actions/runs/47535963788)).
- [ ] Validate the linked native C ABI regression for reusing one L2 snapshot buffer through bid and ask cancellation; require all five exact-head CI jobs before merging.
- [ ] Complete transitive dependency-license and advisory audit, unsafe pointer/lifetime and panic-abort review, and public API contract audit. Earlier pending statements about canonical Cargo.lock and old PRs are historical; current GitHub state is authoritative.

## Phase 1 native C L2 metadata contract (2026-12-05)
- [x] PR #53 merged at `a6dfa7bb3f1142efb2d9d47788a0259e12633397` after all five jobs passed on exact head `6f61e04f589583cc850c2f0303a6f186a3db25a3` (Actions [47542069744](https://github.com/koushik4475/apex-match/actions/runs/47542069744)); native C ABI smoke test and three-platform lockfile comparison succeeded.
- [ ] Validate linked C L2 snapshot symbol ID and resting-order counts for bid/ask, including metadata after cancellation, on the exact final head before merging.
- [ ] Phase 1 remains incomplete: transitive dependency-license/advisory audit, unsafe FFI pointer and lifetime review, panic-abort behavior, and API contract validation. CI success is not evidence that arbitrary invalid pointers are safe.

## Phase 1 native C L2 aggregate-count regression (2026-12-05)
- [x] PR #54 merged as `ee8e0bc74da29ec1089a7ffb66b1a60fc9e48a29` after all five exact-head jobs passed on `562e6c9d386549c89939305461e1ecfbd0cf0bcc` (Actions [47547246887](https://github.com/koushik4475/apex-match/actions/runs/47547246887)). Native C ABI and lockfile job logs inspected; 15 verifier tests passed and three platform hashes matched.
- [ ] Validate native C L2 same-price aggregation: two resting bids must report order_count 2 and summed quantity; cancelling each order must decrement count and quantity, then clear the level. Require exact-head CI and review before merge.
- [ ] Phase 1 exit still blocked on transitive dependency license/advisory audit, unsafe FFI pointer/lifetime and panic-abort review, and public API contract audit. Historical pending entries above are superseded by verified GitHub state.

## Phase 1 native C ask-side aggregation regression (2026-12-06)
- [x] PR #55 merged as `d912a8a3f567b677d17ad0ccef25c66503e5136a` after five successful checks on exact head `6e8860ee6d56d3e2c0a80ccae0fa19430235664f` (Actions [47553578681](https://github.com/koushik4475/apex-match/actions/runs/47553578681)); native C ABI job passed, lockfile checker ran 15 tests and three platform hashes matched.
- [ ] Validate the linked C ABI ask-side same-price aggregation regression: two sells aggregate quantity and count, successive cancellations decrement then clear the reused snapshot buffer. Require all five exact-head checks and patch review before merge.
- [ ] Phase 1 remains blocked on transitive dependency-license and advisory audit, unsafe FFI pointer/lifetime and panic-abort review, and public API contract audit. No Phase 2+ or release/deployment completion is asserted.

## Dependency-license inventory checkpoint (2026-12-06)
- [x] Add deterministic locked Cargo metadata license inventory generator and unit tests (Phase 1 feature branch).
- [ ] Execute the inventory on all resolved dependencies, review SPDX expressions and license files against an explicit approved policy, and archive evidence; missing metadata must be investigated rather than silently approved.
- [ ] Perform vulnerability advisory scanning separately; license metadata is not an advisory or security audit.
- [ ] Verify exact-head CI and merge only after required checks pass.

## License metadata correctness follow-up (2026-12-06)
- [x] PR #57 merged as `2fb1e28f698a04cec4f13db4dbf851c2268c3471` after five exact-head jobs passed on `1707e5a51aa05ca100356eda268c176a980b1710` (Actions [47577120407](https://github.com/koushik4475/apex-match/actions/runs/47577120407)). The generator is tested in CI, but the actual resolved license inventory is not yet generated or approved.
- [ ] Validate license-file-only third-party crates and malformed metadata on this follow-up PR; merge only after fresh exact-head CI.
- [ ] Execute locked metadata inventory, archive results, review SPDX and license files, and run independent advisory audit. No approval or security clearance is implied.

## Locked dependency-license inventory evidence (2026-12-06)
- [x] PR #58 merged as `1eefea5a11f97ba8b682298be4b5a1ecd84d308b` after all five exact-head jobs passed for `cc084a247bf4e48ff0e5bd30592e773eb6e19f1c` (Actions [47582486846](https://github.com/koushik4475/apex-match/actions/runs/47582486846)). License-file-only dependency metadata and malformed metadata are covered by regression tests.
- [ ] Execute the *actual* `cargo metadata --locked` inventory in Ubuntu CI and archive the JSON as a 30-day workflow artifact. This PR introduces the job; its result must be verified before merging.
- [ ] Download and review the complete archived inventory against an approved SPDX/license-file policy. A successful artifact upload is **not** license approval; artifact retention is time-limited.
- [ ] Perform independent vulnerability advisory scanning, unsafe FFI pointer/lifetime and panic-abort review, and public API contract review. Phase 1 and later phases remain incomplete.

## Phase 1 dependency inventory review report (2026-12-06)
- [x] PR #59 merged as `8b7267d084504f58561753b1e4d2c56e9dda155b` after five exact-head CI jobs passed on `c6b253950952a776b594ddfd24f4ccc72f2e93a8` (Actions [47587700128](https://github.com/koushik4475/apex-match/actions/runs/47587700128)). Downloaded and inspected artifact 15961341497: 88 packages (87 third-party), zero missing license metadata, no duplicate package identities. Some crates use legacy slash-separated license expressions, so this is not SPDX approval.
- [ ] Validate and merge conservative review-report generator: flags legacy slash syntax, missing metadata, and license-file entries; always records `approved: false`. Archive report with inventory after exact-head CI passes.
- [ ] Independently verify license texts and expressions against an approved policy, run vulnerability-advisory scan, audit FFI lifetimes/panic-abort and public API contracts. Phase 1 and subsequent phases remain incomplete.

## Phase 1 review-report identity validation (2026-12-06)
- [x] PR #60 merged as `57775917b3318c7ad69549806bb54daea6785d1f` after five exact-head checks passed on `80251034e0ba5a1170921c8a3d3c5db3937cff77` (Actions [47593317449](https://github.com/koushik4475/apex-match/actions/runs/47593317449)); Ubuntu executed five report tests and archived inventory/review artifact 15962694658.
- [ ] Validate duplicate package-identity rejection in review reports (name/version/source), preserve distinct sources, and reject malformed source metadata. Merge only after exact-head CI and patch review.
- [ ] Independently audit SPDX/license texts and advisories, FFI lifetimes/panic-abort and public API contracts. No legal approval, Phase 1 completion, or v1.0.0 release is claimed.

## Phase 1 license finding provenance (2026-12-06)
- [x] PR #61 merged as `69c522995ba80670f3c583937e9763160e8b38a1` after five exact-head jobs passed for `072089c4743f4923110cf84054d2440416d53343` (Actions [47597689146](https://github.com/koushik4475/apex-match/actions/runs/47597689146)).
- [ ] Preserve dependency source in each flagged license finding so packages with equal name/version but distinct sources remain distinguishable; test deterministic output. Await exact-head CI and patch review.
- [ ] Complete independent SPDX/license-file policy and vulnerability advisory review, unsafe FFI/panic-abort audit, and public API contracts. Phase 1 and later phases remain incomplete.

## Phase 1 license placeholder review (2026-12-06)
- [x] PR #62 merged as `cae6f091802c1fed9cbfd91033926004f47cb389` after all five exact-head jobs passed for `49bf41b95787bf1d9901167af69cfe7a388a01da` (Actions [47603280742](https://github.com/koushik4475/apex-match/actions/runs/47603280742)); Ubuntu license-review tests and three-platform lockfile comparison passed.
- [ ] Flag common non-SPDX placeholder license strings for manual investigation without granting approval. Require exact-head CI and patch review before merging.
- [ ] Complete full SPDX/license-text policy review, independent vulnerability-advisory scan, unsafe FFI lifetime and panic-abort audit, and public API contracts. Phases 1–6 and v1.0.0 release/deployment are not complete.

## Phase 1 custom SPDX reference audit (2026-12-06)
- [x] PR #63 merged at `416278f738c0fd090e41abefd9b0d815a701376f` after all five exact-head CI jobs passed for `b0af3ad5839f8a991d8f9be93a07913af7cdf4d3` (Actions [47608270699](https://github.com/koushik4475/apex-match/actions/runs/47608270699)).
- [ ] Flag SPDX `LicenseRef-*` and `DocumentRef-*:LicenseRef-*` custom license references for human inspection; exact-head CI and code review required before merging.
- [ ] Complete independent license-text/SPDX policy review and vulnerability-advisory scanning; unsafe FFI lifetime, panic-abort and public API contract audits remain open. No phase or release completion claim.

## Phase 1 audit checkpoint (2026-12-06)
- [x] PR #64 merged at `24e564f4677eb8a8cdee8ed5091b36f0b4720a9a` after five exact-head jobs passed on `e1908cdb59b104902126038027dd958cadb06fd5` (Actions run 47612821090). Custom SPDX license references are flagged for human review.
- [ ] Reject whitespace-only package names, versions, and source identifiers in license reports (this feature branch); require exact-head CI and review before merge.
- [ ] Complete independent vulnerability advisory and legal license-policy review, unsafe FFI pointer/lifetime and panic-abort audit, and public API contract validation before closing Phase 1.

## Phase 1 dependency metadata checkpoint (2026-12-06)
- [x] PR #65 merged as `1627aac645b78bbc3da6ae3c582ffe98f8955f51` after all five jobs passed for head `b24b2f18e703351caccccf10bdd8427cdfcaf753` (Actions run 47617385995).
- [ ] Review this branch's detection of `NOASSERTION` and alternate `SEE LICENSE IN <filename>` placeholders; verify exact-head CI before merging.
- [ ] Complete human license-policy review, independent vulnerability-advisory scan, unsafe FFI lifetime review and public API contract audit. A report with `approved: false` is not a policy approval.

## Phase 1 license audit follow-up (2026-12-06)
- [x] PR #66 merged at `bec2c668094f2d8549ed2e1117e0c807389e30fe` after exact-head `9859df34d54e022b2c8f40ecdd31ff28df52eba6` passed all five jobs (run 47627741094).
- [ ] Review SPDX `NONE` and bare `SEE LICENSE` / `SEE LICENCE` metadata as non-approval placeholders; regression coverage proposed on `phase1-license-none-placeholder-review`, subject to exact-head CI and review.
- [ ] Complete independent RustSec advisory scan, human license-policy signoff, unsafe FFI/panic audit and API contract validation before Phase 1 exit.

## Phase 1 inventory completeness checkpoint (2026-12-06)
- [x] PR #67 merged at `6c841c2bf2a7994a13ab360a2cc5a135a481469c` after all five CI jobs passed for `b132320b88f59edf7a06e3f5e38d05bef18813d2` (Actions run 47638254793).
- [ ] Reject empty license inventories so a broken upstream inventory generator cannot produce a misleading empty review report; regression test proposed in this branch, pending exact-head CI and review.
- [ ] Complete independent vulnerability-advisory scan, human license-policy signoff, FFI lifetime/panic audit and public API contract review. Phases 1–6 and v1.0.0 release/deployment remain unverified.

## Phase 1 FFI allocation-bound audit (2026-12-06)
- [x] Inspected `apex_engine_create`: unchecked C `size_t` reaches `next_power_of_two()` and `Vec::with_capacity()`. In release `panic=abort`, `catch_unwind` cannot contain overflow panics or allocation aborts.
- [ ] PR for capacity guard: reject capacities above 1,048,576 before rounding/allocation; add Rust and linked C regressions for `SIZE_MAX` and just-above-limit input. Require all five exact-head CI jobs and code review before merge.
- [ ] This bounds *requested* capacity but does not guarantee allocation succeeds under memory pressure. Audit allocation-failure behavior, C handle ownership, and remaining FFI panic boundaries before declaring Phase 1 complete.

## Phase 1 FFI default-capacity regression (2026-12-06)
- [x] PR #69 merged at `ece97302eb2446fdb5f295c022b6ff512c3ac698` after five successful jobs on exact head `aed5a3c493d16bf9759e99bb1495613ca3497ed6` (Actions run 47654880091); linked C smoke test exercised oversized capacities.
- [ ] Verify the supported zero-capacity constructor path through submit/cancel/destroy in the current PR, then merge only after exact-head CI and review.
- [ ] Audit allocation failure, forged/dangling C handles, exclusive access and remaining panic-abort boundaries; a capacity limit does not make these safe.
- [ ] Complete independent vulnerability advisory review, human license-policy signoff, public API contract review and remaining Phase 1 gates before starting Phase 2.

## Phase 1 FFI input-validation ordering (2026-12-06)
- [x] Verified main `e3a9ada8dc888f184110fe24478f102ff96af98f` and five successful jobs in push run 47672496288; no open PRs before this branch.
- [x] Proposed validating all four C order discriminants before creating an exclusive mutable engine reference; added rejected-then-valid submission/cancel regression.
- [ ] Require exact-head CI (Ubuntu, Windows, macOS, native C/C++ FFI, canonical Cargo.lock) and review before merging this PR.
- [ ] Remaining Phase 1 gates: independent advisory scan, human license approval, FFI ownership/concurrency/panic-abort and allocation-failure audit, public API contract validation. No Phase 2–6 or v1.0.0 deployment claims.

## Phase 1 FFI regression checkpoint (2026-12-06)
- [x] PR #71 merged at `9acf7e0a8cd7765528ed3d2e924d3b59d9b6ec9b` after all five jobs passed for exact head `bdcb0dc5d2db2ebc74b77c72d32be46e8f6f9483` (Actions run 47679366803); invalid C order discriminants are checked before mutable engine access.
- [ ] Independently validate every invalid C order discriminant (side, order type, TIF, STP) and subsequent valid lifecycle via the new regression PR; require exact-head five-job CI before merge.
- [ ] Finish FFI ownership, aliasing, concurrent-access and panic-abort audit, public API contract validation, independent vulnerability advisory scan and human license approval before Phase 1 exit.

## Phase 1 public constructor capacity contract (2026-12-07)
- [x] Verified `main` `839c5846d647c661ee4e07178d01f034fba2b474`, no open PRs, and five successful jobs in [push run 47697439563](https://github.com/koushik4475/apex-match/actions/runs/47697439563).
- [ ] Publish the existing FFI constructor default and upper capacity bounds in the C header; linked C regression uses the public limit rather than a duplicated magic number. This change requires exact-head five-job CI and review before merge.
- [ ] Independently audit RustSec advisories and license text, FFI ownership/concurrency/abort and public API contracts before Phase 1 signoff. No release/deployment claim.

## Phase 1 cancellation error-code contract regression (2026-12-07)
- [x] Verified `main` `bf4e2b7da887c632712f4d5977283278e89418ae`, no open PRs, and all five successful jobs in [push run 47710045045](https://github.com/koushik4475/apex-match/actions/runs/47710045045).
- [x] Added Rust FFI regression asserting missing and repeated cancellation return `-2`, while a valid order can still be submitted and cancelled after the first rejection.
- [ ] Require five successful exact-head CI jobs and patch review before merging this regression.
- [ ] Main currently reports branch protection disabled; configure protection/rulesets through authorized repository administration rather than claiming protections are enforced.
- [ ] Phase 1 still requires independent advisory scanning, human license-policy signoff, allocation/FFI ownership/concurrency/panic-abort audit and broader API contract validation. No phase 2–6 or v1.0.0 completion claim.

## Phase 1 linked native C cancellation contract (2026-12-07)
- [x] PR #74 merged at `f8806ebfea02aa8363918de767fd1a3d62ad8153` after five successful exact-head jobs for `8e0088497a1923f804a78d5638620d537f793b2c` ([CI run 47715790479](https://github.com/koushik4475/apex-match/actions/runs/47715790479)).
- [x] Added linked C ABI regression for missing-order cancellation returning `-2` before a valid order lifecycle, complementing the Rust regression.
- [ ] Require exact-head CI and review before merging the linked C regression.
- [ ] Phase 1 exit remains blocked on independent advisory scanning, human license signoff, FFI ownership/concurrency/abort and allocation audits, public API contract review, and authorized branch protection configuration.

## Phase 1 wrong-symbol cancellation contract (2026-12-07)
- [x] Confirmed main at `a03d47c5ebe194e75db8f612587bf677bb141c22`; no open PRs at branch creation; main push CI run 47728761472 completed all five jobs successfully.
- [ ] Verify exact-head CI for the wrong-symbol cancellation regression on `phase1-ffi-wrong-symbol-cancel-contract`; do not merge without all required jobs passing.
- [ ] Audit FFI handle ownership, exclusive access and panic-abort behavior; complete independent dependency advisory and human license review before Phase 1 signoff.
- [ ] Historical pending PR statements above are superseded by verified merges; Phase 2 through Phase 6 and v1.0.0 release/deployment remain unverified.

## Phase 1 native ABI verification checkpoint (2026-12-07)
- [x] PR #76 merged at `ee6727746639c883d7f31f03bd8a6cb7ec9fe759`; main CI run 47748628764 passed all five jobs.
- [ ] Native C wrong-symbol cancellation L2-preservation regression is proposed on branch `phase1-native-c-wrong-symbol-cancel`; require exact-head CI on Ubuntu, Windows, macOS, C/C++ FFI and lockfile comparison before merge.
- [ ] Phase 1 exit remains blocked on independent dependency advisory and license-policy review, unsafe FFI handle ownership/concurrency and panic-abort/alloc failure review, and broader API contract audit. Do not infer release readiness from ABI smoke tests.

## Phase 1 CI assertion integrity checkpoint (2026-12-07)
- [x] Verified `main` `59420c60574cbe9e4de6eaf79e59d959bd96e544` and five successful jobs on Actions run 47763450797; no open PRs at baseline.
- [ ] Integrate the native C `NDEBUG` compile-time guard after exact-head CI and review. The linked C smoke test relies on `assert()` for all runtime ABI checks; compiling it with `-DNDEBUG` would silently skip those checks. This guard makes such a build fail rather than report false success.
- [ ] Complete independent RustSec scan, license signoff, FFI pointer/ownership/concurrency audit and release panic-abort review before Phase 1 signoff. Historical pending PR entries above must not override newer merged checkpoints.


## Phase 1 assertion-integrity negative CI (2026-12-07)
- [x] PR #78 merged at `4cdfde4f18001179f773f52773879a87949403fb` after all five jobs passed for exact head `fb2e9e55df8b2dc3fe552bd5b4b11c7942b43567` ([CI run 47771544550](https://github.com/koushik4475/apex-match/actions/runs/47771544550)).
- [ ] Require exact-head five-job CI for the negative `-DNDEBUG` compilation regression on branch `phase1-ffi-ndebug-negative-ci` before merge; confirm failure is specifically due to the assertion-integrity guard, not unrelated compilation errors.
- [ ] Phase 1 exit still requires independent advisory scan, human license approval, FFI ownership/concurrency and allocation/panic-abort audit, public API contract validation and authorized branch protection.

## Phase 1 integration and CI checkpoint (2026-12-07)

- [x] PR #79 merged as `5de295e693f827d28d0a2a0d3e58582d85d90c5a` after exact-head five-job CI (run 47780565130). The negative `-DNDEBUG` guard is integrated; earlier pending statements about #79 are historical.
- [ ] The subsequent main push run [47788747953](https://github.com/koushik4475/apex-match/actions/runs/47788747953) did **not** pass: Ubuntu, Windows and native C/C++ succeeded; macOS was cancelled and lockfile comparison skipped. Do not claim a green main push.
- [ ] Review and validate the null-output snapshot regression in PR CI before merging. It asserts that a rejected null output pointer does not alter an existing order, book level or sequence.
- [ ] Phase 1 exit remains blocked on independent RustSec advisory scan, human license-policy approval, FFI pointer aliasing/ownership/concurrency review, release panic-abort and allocation failure policy, and public API contract audit. No deployment or release signoff.

## Phase 1 checkpoint (2026-12-07): unknown-symbol snapshot ABI contract
- [x] Confirmed `main` at `6c7c1a074e1f2e8c8907bef8abd1734e254baea3` and no open PRs before this change.
- [x] Added an integration regression on branch `phase1-ffi-missing-symbol-output-contract`: unknown-symbol L2 lookup must return `-2` without modifying any caller-owned output field; a subsequent valid submit and snapshot must still succeed.
- [ ] Verify exact-head Ubuntu, Windows, macOS, native FFI and canonical lockfile CI before merge. No release claim from this regression alone.
- [ ] Investigate repeatedly cancelled macOS job on main run 47830659704 (latest observed retry cancelled, lockfile comparison skipped); preserve branch protections and avoid treating skipped jobs as passing.
- [ ] Complete substantive unsafe/FFI ownership, concurrency, allocation/panic policy, dependency advisory and human license audits; reconcile superseded historical pending entries before Phase 1 exit.

## Phase 1 checkpoint (2026-12-07): C/C++ fill and report layout audit
- [x] Inspected integrated `main` at `c787bcd1f0757a188f82998d073ecd293e34e3e0`; no open PRs were returned at inspection.
- [x] Reviewed the public C fill and execution-report structs. Added C11 and C++20 compile-time size, enum-width and field-offset assertions on branch `phase1-c-abi-fill-report-layout`. These types have no corresponding exported Rust runtime report API yet; assertions guard the current C layout only, not cross-language interoperability.
- [ ] Main push run [47877353701](https://github.com/koushik4475/apex-match/actions/runs/47877353701) had Ubuntu, Windows and native C/C++ pass; macOS was cancelled and lockfile comparison skipped. Requested a targeted macOS retry; verify its outcome, do not count skipped jobs as passing.
- [ ] Require all five exact-head checks for this PR, then review before merge. No Phase 1 completion claim.
- [ ] Perform independent RustSec advisory scan, human dependency-license approval, FFI ownership/concurrency and release panic-abort/allocation-failure review; verify any future Rust report representation independently against the public C layout.

## Phase 1 RustSec advisory gate (2026-12-08)
- [x] Verified PR #82 merged at `c1c0355d5b7c647fdd288c478ded89dd7c01f5d9`; no open PRs at start of this work.
- [x] Added an independent RustSec advisory check of the tracked `Cargo.lock` to CI using pinned `cargo-audit 0.21.2`, without ignoring advisories or changing existing tests.
- [ ] Validate the new security job and all existing required jobs on the exact PR head; investigate and remediate any dependency advisories or toolchain incompatibilities before merge.
- [ ] Human review of license inventory and FFI ownership, concurrency, allocation-failure and panic-abort policy remains required; an advisory scan alone does not complete Phase 1.

- [x] CI run [47953617385](https://github.com/koushik4475/apex-match/actions/runs/47953617385) revealed `cargo-audit 0.21.2` cannot parse RustSec CVSS 4.0 advisory `RUSTSEC-2026-0009`; installation passed but advisory scan failed before checking dependencies. Upgraded pinned scanner to `0.22.0` (CVSS 4 support) on this PR; verify exact-head CI and investigate any actual advisories. macOS was cancelled and lockfile comparison skipped on that run; neither counts as passing.

- [x] Exact-head CI [47961624601](https://github.com/koushik4475/apex-match/actions/runs/47961624601) on `18b0e27bbf81f06ef497e3b5ddac53631f8622c1`: scanner `cargo-audit 0.22.0` installed, loaded 1,627 advisories and scanned 88 locked crates. Ubuntu, Windows, macOS, native C/C++ and lockfile comparison all passed; **RustSec failed with two real vulnerabilities**, so do not merge.
- [ ] Remediate `serde_json 1.0.154` vulnerabilities [RUSTSEC-2026-0650](https://rustsec.org/advisories/RUSTSEC-2026-0650) (untrusted `Value` stack overflow) and [RUSTSEC-2026-0649](https://rustsec.org/advisories/RUSTSEC-2026-0649) (`RawValue` map JSON validation bypass). Both require `serde_json >=1.0.157`. Generate and commit a Cargo-produced canonical lockfile (e.g. `cargo update -p serde_json --precise 1.0.157`), verify full locked CI, then rerun the unmodified advisory gate; never hand-edit registry checksums or ignore advisories.
- [ ] Investigate yanked `pin-project-lite 0.2.18` (transitive through `futures-util` / `js-sys` / `web-sys` / `plotters` / `criterion`) and update the lockfile with Cargo to a non-yanked compatible resolution. RustSec currently reports this as a warning, not a third vulnerability; retain visible triage.

- [x] 2026-12-08 run [47970211764](https://github.com/koushik4475/apex-match/actions/runs/47970211764) at `63461730bec049a661485028eab85106f1380906`: five existing jobs passed; RustSec failed on the same two `serde_json 1.0.154` advisories, with one yanked `pin-project-lite 0.2.18` warning. Logs independently rechecked.
- [ ] PR #83 now includes a **failure-only candidate lockfile artifact** step: Cargo updates `serde_json` to `1.0.157`, refreshes `pin-project-lite`, verifies resolution and uploads the generated `Cargo.lock` for review. This does **not** modify the tracked lockfile or make the failing RustSec check pass. Inspect the artifact and its diff, commit the Cargo-generated file on this branch, then require all six exact-head CI checks before merge. If generation fails, diagnose logs and adjust the workflow without suppressing advisories.

- [x] 2026-12-08 run [47978870665](https://github.com/koushik4475/apex-match/actions/runs/47978870665) on `7038e4511c46800413c365b5aeeafbb38d853688`: all five existing jobs passed, RustSec failed on the two `serde_json` advisories; the failure-only Cargo update succeeded and uploaded artifact `16131284150`. Its CI log records the complete two-package Cargo-generated diff: `serde_json 1.0.154 -> 1.0.157`, `pin-project-lite 0.2.18 -> 0.2.19`, including registry checksums. Applied that exact generated diff to the tracked `Cargo.lock` in commit `c7c2fae860df834f83faedd6a76a3aa103e80604` (blob `820cfd745a00fac1f1ab148119e2ed515e3cd149`); no unrelated packages changed.
- [ ] Verify all six checks on the updated exact PR head, including RustSec, and inspect lockfile consistency; do not merge until successful and reviewed. Human license and FFI safety approval remain outstanding.

## Phase 1 verified RustSec integration checkpoint (2026-12-08)
- [x] PR #83 exact head `85421736e67e7b9422d7aa2ae3c6b8d2d0b032d4` passed all six GitHub Actions jobs in [run 47986182573](https://github.com/koushik4475/apex-match/actions/runs/47986182573): Ubuntu, Windows, macOS, native C/C++ FFI, canonical lockfile comparison, and RustSec audit.
- [x] RustSec `cargo-audit 0.22.0` scanned 88 locked crates against 1,627 advisories without vulnerability suppression. Tracked lockfile contains `serde_json 1.0.157` and `pin-project-lite 0.2.19`; all three platform lockfiles matched SHA-256 `f93af9182f0dc6704a985baf94a35aca320e2d02be2d3c27801e9839da4dceb6`.
- [x] PR #83 merged with expected-head validation as `964e5789d9089933d568444f354e11a9f2bf81a6`. Earlier unchecked items above are historical; this checkpoint supersedes their pending PR #83 status.
- [ ] Obtain human sign-off on dependency-license review inventory and policy; generated reports alone are not approval.
- [ ] Review and test FFI ownership, lifetime, thread-safety, allocation failure, unwind/panic and API contract invariants; record each finding and evidence.
- [ ] Reconcile stale historical Phase 1 entries and confirm Phase 1 exit criteria before beginning Phase 2. No v1.0.0 or deployment claim.

## Phase 1 FFI poll boundary regression (2026-12-08)
- [x] PR #85 merged at `f063cdea63bdff51c540e42bd93ec82213316553` after all six CI jobs passed on exact head `1d8bc09d6cf0b2231cd34a06a909311d4be40009` (run 48009879752): Ubuntu, Windows, macOS, native C/C++ FFI, RustSec and canonical Cargo.lock comparison. Public C ABI polling now has `SIZE_MAX` and independent-handle regression coverage; this does not establish concurrent-handle safety.
- [ ] Complete FFI pointer ownership/aliasing, release panic-abort and allocation-failure policy audits, and human license approval before Phase 1 exit. Phase 2–6 and release/deployment remain unverified.

## Phase 1 capacity boundary regression (2026-12-08)
- [x] PR #87 merged as `14c68173e3899350e059f29211b3af6c1ce8b782` after all six jobs passed for exact head `caee960e7c6941da2f190eed00f81584c0f671d1` in Actions run 48028650098 (Ubuntu, Windows, macOS, native C/C++ FFI, RustSec, canonical Cargo.lock comparison). Tests reject `usize::MAX` and capacities above the 1 Mi-entry constructor cap, check null-handle polling, and preserve an existing independent engine.
- [ ] Audit allocation failure behavior within the accepted capacity range, C ABI pointer ownership/concurrency, panic-abort policy and human dependency-license approval. These tests do not establish memory-exhaustion safety or Phase 1 completion.

## Phase 1 accepted FFI capacity contract (2026-12-08)
- [x] PR #88 merged as `e68ddfc8df0b7fdfdd0de2b43708c08719b97f53` after six successful exact-head CI jobs for `f7c3c39110de696cc09c11f115281b817c4fcee3` (run 48059627498).
- [ ] Verify `tests/ffi_small_capacity_contract.rs` against all six exact-head CI jobs before merge. It checks zero/default, one and non-power-of-two capacities with submit/cancel/poll and one-time destruction; it does not prove allocation-failure safety or concurrent access safety.
- [ ] Complete pointer ownership, aliasing/concurrency, allocation-failure and panic-abort audits, dependency-license human approval and authorized branch protection before Phase 1 exit. Phases 2–6 and v1.0.0 release/deployment remain unverified.

## Phase 1 symbol-isolation regression (2026-12-09)
- [x] PR #89 merged at `a137d249ccf384acf1a934c4561efbf3b31d8350` after six exact-head checks passed on `56718cb5d9b45d16f052c44f2fd016ee60199a21` (run 48195564214).
- [ ] Validate `tests/ffi_symbol_isolation_contract.rs` on exact-head CI before merging: same order ID on two distinct symbols, independent bid/ask books and sequence preservation after cancelling another symbol, across capacities 1, 3 and 17.
- [ ] Phase 1 exit remains blocked on pointer ownership/aliasing/concurrency audit, allocation failure and panic-abort review, human license approval, and authorized branch-protection verification. Do not infer release readiness from regression coverage.

## Phase 1 FFI audit evidence (2026-12-09)
- [x] PR #90 merged at `c73a4db5d6022e304057307bc9820b159be289f0` after all six exact-head jobs passed for `c9f60d8a1149f57cb13a0a2b301e94d4756b0f8b` (run 48214862697); native C/C++ FFI, Ubuntu, Windows, macOS, RustSec and canonical Cargo.lock comparison all succeeded.
- [x] Record code-level ownership, aliasing/concurrency, allocation failure and release panic-abort findings in `docs/ffi-safety-audit.md`. This is audit evidence, not safety certification.
- [ ] Define and verify a safe integration policy for single-owner handles and serialized access; decide whether runtime synchronization is required.
- [ ] Review fallible allocation and fail-stop panic behavior, human dependency-license sign-off and authorized branch-protection evidence before Phase 1 exit.

## Phase 1 snapshot output initialization follow-up (2026-12-09)
- [ ] Verify and merge the C ABI snapshot initialization fix only after exact-head cross-platform, native FFI, RustSec, and lockfile CI. Construct the complete result before `ptr::write` to permit uninitialized caller-owned output without creating a Rust reference to uninitialized storage.
- [ ] FFI handle ownership/concurrency, allocation failure, release panic-abort, dependency-license approval, and branch-protection review remain unresolved. No release or deployment claim.


## Phase 1 current checkpoint — 2026-12-09 (snapshot ABI regression)

This checkpoint supersedes older *pending* statements about PR #23 and earlier FFI PRs; historical entries remain for provenance.

- [x] PR #23 canonical tracked Cargo.lock was merged (`2be31fd5f7d067e27d238f216f7920d6667ce604`). Do not treat historical #23 pending items as current blockers.
- [x] PR #92 snapshot initialization fix merged at `2b386cd8d1c25cfeb72c7add805e1ed6f22b2ebe`; successful L2 snapshot writes fully initialized caller-owned C output without reading uninitialized storage.
- [ ] PR #93 (`phase1-ffi-snapshot-failure-preservation`) adds failure-output preservation, empty-book zeroing, and ask-side initialization regression coverage. Exact head before this roadmap update: `f9444b650ac467c057b1b2362f6be623521c44c9`. CI run 48323594054: Ubuntu, Windows, native C/C++ FFI and RustSec passed; macOS cancelled; dependent Cargo.lock comparison skipped. **Do not merge until all required checks pass on the new exact head**, review is complete, and the PR is ready.
- [ ] Investigate recurring macOS cancellations using available runner/job evidence; `BlobNotFound` logs do not establish a code failure or infrastructure cause. Do not weaken the macOS or lockfile gates.
- [ ] Audit exported-handle concurrency, pointer ownership and lifetime contracts; add deterministic adversarial tests for confirmed gaps.
- [ ] Validate allocation-failure and panic-abort behavior at FFI boundaries; reconcile release-profile policy with documented guarantees.
- [ ] Complete dependency-license approval, required-check/branch-protection verification and Phase 1 integrated exit review before advancing to Phase 2.
- [ ] Phases 2–6 and v1.0.0 remain unverified; maintain simulated-funds-only behavior and do not provision paid or public infrastructure without authorization.


## Phase 1 verified integration checkpoint — 2026-12-10

- [x] PR #93 merged as `d522669401917b053e4d00a013f9e3012d47cb07` after exact-head `2c8710bfae9209ef80ee5aabdb895703515d761e` passed all six CI jobs in Actions run [48418983810](https://github.com/koushik4475/apex-match/actions/runs/48418983810), including macOS and byte-identical canonical Cargo.lock across Ubuntu, Windows, and macOS. Earlier cancellation notes are historical.
- [ ] PR for timestamp preservation regression (`phase1-ffi-snapshot-timestamp-regression`) must pass all exact-head checks before merge.
- [ ] Phase 1 remains open: audit single-owner FFI handles and concurrency/lifetime contracts, allocation failure and panic-abort policy, human dependency-license sign-off, branch protections, and integrated exit criteria. Do not mark Phase 2 or v1.0.0 complete without evidence.

## Phase 1 C ABI cross-symbol regression — 2026-12-10

- [x] Added a focused regression test for two symbols sharing one engine: cancelling the first symbol must empty only its book, while the second symbol's full L2 snapshot and sequencing metadata remain unchanged. Commit `144706483275a9d0a0f805fd5f5f7765ae3d240c` on `phase1-ffi-snapshot-symbol-isolation`.
- [ ] Require all exact-head CI checks and review before merging this regression test. This does not close the remaining FFI ownership/concurrency, allocation-failure, panic-abort or dependency-license sign-off items.

## Phase 1 repeated FFI snapshot read contract — 2026-12-10

- [x] PR #95 merged at `aaecb4c2cad63b60d26b4bc404aa85051d6dda43`; six exact-head CI jobs passed on `38e32d5d6347fa8a313dc19bc9639b22ee80f193` (run 48463886337). Main push CI run 48471797328 also passed all six jobs.
- [ ] Validate the repeated-read regression on this feature branch against Ubuntu, Windows, macOS, native C/C++ FFI, RustSec and canonical Cargo.lock comparison. Snapshot reads must not advance sequence or mutate either book at capacities 1, 3 and 17.
- [ ] This regression does not establish FFI concurrency safety, fallible allocation, panic recovery or human license approval. Complete these Phase 1 exit gates before advancing to Phase 2.

## Phase 1 snapshot audit reconciliation — 2026-12-10

- [x] PR #96 merged as `444877d73a5b161330eacd9569d4c22e3e6cafe2` after six exact-head jobs passed on `7994be4d074cb025ba90ef36948d84d86ad9b082` (Actions run 48479490025). The prior repeated-read pending item is historical.
- [x] Correct `docs/ffi-safety-audit.md` to match `src/ffi.rs`: successful L2 snapshot writes accept properly aligned **uninitialized** caller-owned storage and initialize the entire result with `ptr::write`; error returns leave storage untouched, so callers must not read it if it was uninitialized.
- [ ] Verify this documentation correction on its exact PR head before merge. Continue single-owner/concurrency, fallible allocation, panic-abort, human license approval and authorized branch-protection review. No Phase 1 exit or v1.0.0 claim.

## Phase 1 null-output regression and CI gate — 2026-12-10

- [x] PR #97 merged into `main` at `8cdb7e69c3aa08da4d63f8a1aceb17ea53e34751`; the corrected snapshot contract is integrated.
- [x] PR #98 adds a regression proving repeated null snapshot-output requests return `-1` without changing a live book, and that subsequent valid reads succeed. Reviewed the 70-line test against the FFI implementation.
- [ ] PR #98 original head `eee1d94749b9ae8596104307b401d3d2710ca9f2` had Ubuntu, Windows, native C/C++ FFI and RustSec successes, but macOS cancelled and canonical Cargo.lock comparison skipped in [run 48524320126](https://github.com/koushik4475/apex-match/actions/runs/48524320126) (attempt 4, overall failure). The cancelled macOS job yielded no steps; its log download returned `BlobNotFound`. This is not evidence of a test failure or an infrastructure root cause.
- [ ] Revalidate **the latest PR head**, including this roadmap update, on all six checks. Do not merge on a cancelled macOS job or skipped lockfile comparison. Review mergeability and exact head SHA before merging.
- [ ] Phase 1 exit still requires FFI handle ownership/concurrency, allocation-failure and panic-abort policy, human dependency-license approval, and branch-protection verification. Phases 2–6 and v1.0.0 are not complete. Paper-trading only; no real funds or paid infrastructure.

## Phase 1 null-engine snapshot contract — 2026-12-11

- [x] PR #98 merged as `3024e88b0b8e27a7b3c1598c9cbdd69374271b6a` after six successful exact-head jobs in [run 48626778237](https://github.com/koushik4475/apex-match/actions/runs/48626778237); previous PR #98 pending statements are historical.
- [x] Added `tests/ffi_null_handle_snapshot_contract.rs` on `phase1-ffi-null-handle-snapshot-contract-20261211`. The test checks that null engine handles return `-1` for existing/missing symbols without modifying an initialized caller snapshot or an independently live engine.
- [ ] Verify the test on all six exact-head CI jobs, review the diff and merge only when required checks pass. The new test does not validate forged/dangling handles, concurrency or OOM behavior.
- [ ] Post-merge main push run [48651354067](https://github.com/koushik4475/apex-match/actions/runs/48651354067) had Ubuntu, Windows, native C/C++ FFI and RustSec pass, but macOS cancelled and lockfile comparison skipped. A macOS retry was requested; verify its result without treating cancellation as a code failure.
- [ ] Phase 1 exit remains blocked on FFI single-owner/concurrency and allocation-failure policy, panic-abort review, human license approval, authorized branch-protection evidence and integrated exit review. Phases 2–6 and v1.0.0 release/deployment remain unverified. Simulated funds only.

## Phase 1 current checkpoint (2026-12-11, PR #101 candidate)
- [x] PR #100 merged at `4a838c9f0087ad83f1836d479b025674616f1f42`; main push CI run 48720556691 passed all six jobs (Ubuntu, Windows, macOS, native C/C++ FFI, RustSec and canonical lockfile comparison).
- [ ] Validate the new null-snapshot-destination live-book regression on its exact feature-branch head before merging; it must return `-1` and preserve the L2 sequence and bid quantities on a subsequent successful read.
- [ ] Complete FFI exclusive-ownership/concurrency safety review, allocation failure and release panic-abort policy, dependency license sign-off, and branch-protection verification. Do not claim Phase 1 complete until evidence is recorded.
- [ ] Keep all Phase 2–6 acceptance gates open until implemented and verified; no real-money integration or unapproved infrastructure.

## Phase 1 poll and state-isolation checkpoint (2026-12-11)
- [x] Added a regression on a feature branch asserting that empty polls with 0, 1 and `SIZE_MAX` preserve an existing resting bid and L2 sequence; see `tests/ffi_poll_live_book_contract.rs`.
- [ ] Require six passing exact-head CI jobs, review and merge before marking the regression integrated. This does not close the outstanding FFI ownership, panic-abort, allocation failure, license or branch-protection gates.

## Phase 1 integrated status and main CI recovery — 2026-12-11

- [x] PR #101 merged at `6a2fa5287b26b9f1f57a685e9615bad52fe29c57` after all six exact-head checks passed on `39141705faec` (run 48728130303). The earlier pending #101 candidate entry is historical.
- [x] PR #102 merged at `bf06f62cf9b5542ba1c5485e4d8b2a59f331beee` after all six exact-head checks passed on `306be4f268ee0f546cc45ef6f36b0f3d8dc7f55e` (run 48754163233). The earlier pending poll regression entry is historical.
- [ ] The post-merge `main` push CI run [48781407805](https://github.com/koushik4475/apex-match/actions/runs/48781407805) was **not green** at inspection: Ubuntu, Windows, C/C++ FFI and RustSec passed; macOS was cancelled, and the dependent canonical Cargo.lock comparison was skipped. A rerun of cancelled macOS job `149970510536` was accepted. Reinspect that run's latest attempt and the comparison before claiming green main CI. A cancellation alone does not prove a source defect.
- [ ] Finish the Phase 1 exit audit: enforce or formally accept exclusive FFI handle ownership and serialized access; document and validate OOM and release panic-abort policy; obtain human dependency-license approval; establish authorized required-check/branch-protection evidence (main reported unprotected); record a reproducible integrated acceptance run. Do not mark Phase 1 complete or begin Phase 2 integration until these gates are met.
- [ ] Phases 2–6 and v1.0.0 remain unverified. Paper-trading with simulated funds only; no paid infrastructure or real-money routing.

## Phase 1 merged FFI regression and CI gate — 2026-12-12

- [x] PR #104 merged as `4021c08cc9ab2168836cadab030f640bad7858d3`; its eight-case malformed-discriminant live-book regression is integrated. The merge was gated by six successful checks on exact head `4c60be7ff331a6c29570a705a1547c31bd83dd6f` (run 48813507660).
- [ ] PR #103 remains draft and unmerged. On head `fc2562df115126e4b61c36ddf0b07e7a75316c7a`, run [48791115560](https://github.com/koushik4475/apex-match/actions/runs/48791115560) shows Ubuntu, Windows, native FFI and RustSec successful, macOS cancelled without execution steps, and the canonical lockfile comparison skipped. Repeated macOS retries have not established a passing six-job gate. Do not merge or claim an infrastructure root cause from cancellation alone.
- [ ] Revalidate **this updated PR head** against the post-#104 `main` integration tree, inspect every job and its logs, and review mergeability before merge. Historical pending entries above are not current open PRs.
- [ ] Phase 1 exit remains blocked on enforceable FFI handle ownership/serialized access, OOM and panic-abort policy, human dependency-license approval, authorized branch protection and reproducible integrated acceptance. Phases 2–6 and v1.0.0 are unverified; simulated funds only.


## Phase 1 verified main CI after #105 — 2026-12-12

- [x] PR #105 merged at `ce56f9dab355230c0aefafeb0c98b43c4c0f52f3`, adding explicit failure reporting for cancelled or failed test-matrix dependencies of the canonical lockfile gate.
- [x] Post-merge `main` push [CI run 48905271369](https://github.com/koushik4475/apex-match/actions/runs/48905271369) completed successfully on exact `main` head `ce56f9dab355230c0aefafeb0c98b43c4c0f52f3`: macOS, Ubuntu, Windows, native C/C++ FFI, RustSec, and canonical Cargo.lock comparison all succeeded. This supersedes the earlier *historical* failed-main-CI checkpoint; it does not establish completion of Phase 1.
- [ ] PR #103's prior exact-head run [48868174868](https://github.com/koushik4475/apex-match/actions/runs/48868174868) still has cancelled macOS and skipped lockfile comparison at head `f6ecfc5ea081faecc078c3aaef3f07ca2e416357`. Require fresh six-job success on the updated head before merge; do not substitute green `main` CI for PR CI.
- [ ] `main` branch was reported unprotected by GitHub's branch read. Required checks/branch protection need authorized configuration and independent verification; do not bypass checks to merge.
- [ ] FFI handle ownership and concurrency enforcement, OOM/panic policy, human license approval and reproducible integrated acceptance remain open. Phases 2–6 and v1.0.0 remain unverified; simulated funds only.


## Phase 1 release-profile override regression (2026-12-12)
- [x] Verified post-#103 main at `e2b8be4b0f5c18cc1f9003c00c77a31a4cab5d84`; push CI run [48919183448](https://github.com/koushik4475/apex-match/actions/runs/48919183448) passed Ubuntu, Windows, macOS, native C/C++ FFI, RustSec and canonical lockfile comparison.
- [x] PR #106 adds configuration regression guards against release package-specific disabled overflow checks and benchmark profile safety overrides.
- [ ] Require all six successful exact-head checks, inspect logs and review PR #106 before merge.
- [ ] Complete substantive FFI ownership/concurrency, allocation and panic-abort review, human license approval, branch protection and integrated acceptance before Phase 1 exit. Phases 2–6 and v1.0.0 remain unverified.

## Phase 1 benchmark/build profile regression checkpoint (2026-12-12)
- [x] Verified post-PR #106 main at `85c030fcbb9c752c8949772a762852ea7d8d8339`; push run [48930305236](https://github.com/koushik4475/apex-match/actions/runs/48930305236) passed all six jobs, including cross-platform canonical lockfile comparison (15 verifier tests, identical lockfile hashes).
- [x] Added manifest regression guards for per-package benchmark overflow-check overrides and release build-script/proc-macro overflow-check overrides on branch `phase1-bench-package-overrides-20261212`.
- [ ] Require passing six-job exact-head CI, inspect logs and review patch before merging this branch. No release or Phase 1 completion claim.
- [ ] FFI concurrency enforcement, OOM/panic policy, human license approval, branch protection and integrated acceptance remain Phase 1 exit blockers. Phases 2–6 and v1.0.0 are unverified.

## Phase 1 benchmark build-script safety checkpoint (2026-12-12)
- [x] Main commit `1f60be2d136424c16ab0f4bc05f9d25425bec11c` passed all six CI jobs in run 48941493660; canonical lockfiles matched on Ubuntu, Windows and macOS.
- [ ] Validate and merge benchmark build-override overflow-check regression on its exact PR head; this guard does not replace FFI concurrency, panic/allocator review, dependency-license sign-off, branch protection or integrated acceptance.

## Phase 1 development/test arithmetic policy checkpoint (2026-12-12)
- [x] Verified post-PR #108 `main` head `e1f4332e5f204d294471cfdc280ba06e87e6e360`: Actions push run 48951614357 passed Ubuntu, Windows, macOS, native C/C++ FFI, RustSec and canonical lockfile comparison.
- [x] Added regression coverage rejecting disabled integer overflow checks in dev/test Cargo profiles, per-package overrides and build-script/proc-macro overrides (branch `phase1-dev-test-overflow-20261212`).
- [ ] Review diff and require all six exact-head CI jobs before merge; this is not FFI panic containment or runtime allocation-failure evidence.
- [ ] Phase 1 exit still requires FFI concurrency and ownership enforcement, OOM/panic-policy review, human dependency-license approval, branch protection and integrated acceptance. Phases 2–6 and v1.0.0 remain unverified.

## Phase 1 uninitialized C snapshot output regression (2026-12-12)
- [x] Verified post-PR #109 main push CI run 48963271038 passed six jobs on merge commit `7329c48c59b55841f7b51aa9cac0c5db2562b3ac`.
- [x] Added a Rust FFI test using `MaybeUninit<ApexL2SnapshotC>` to verify successful snapshot calls initialize all exposed output fields and unused levels without first reading caller storage.
- [ ] Require exact-head CI, review, and merge for this test branch. This does not prove thread-safe handles, allocation-failure recovery, or panic containment.
- [ ] Remaining Phase 1 gates: enforce FFI ownership/concurrency, review OOM and panic-abort policy, human dependency-license approval, branch protection, integrated acceptance. Phases 2–6 and v1.0.0 remain unverified.

## Phase 1 ask-side uninitialized snapshot regression (2026-12-12)
- [x] Verified post-PR #110 main push CI run 48974024328: six successful jobs; lockfile comparison logs confirm identical Ubuntu/Windows/macOS lockfiles.
- [x] Added ask-only `MaybeUninit<ApexL2SnapshotC>` regression coverage checking the initialized ask level and zeroed unused bids/asks.
- [ ] Review exact-head CI and patch before merge; FFI handle ownership/concurrency, panic-abort/OOM policy, license approval, branch protection, and integrated acceptance remain open Phase 1 gates.

## Phase 1 empty-book uninitialized C snapshot regression (2026-12-12)
- [x] Verified post-PR #111 main `e1aea8d96ac56dad61e7c74b365ac71028335e91`: push Actions run [48984940319](https://github.com/koushik4475/apex-match/actions/runs/48984940319) passed six jobs; inspected canonical Cargo.lock comparison logs confirming identical cross-platform files.
- [x] Added regression coverage for `MaybeUninit<ApexL2SnapshotC>` after canceling the final resting order; verifies successful empty-book snapshots initialize all levels and counts.
- [ ] Require exact-head CI and patch review before merging this branch; do not claim empty-book behavior validated until tests pass.
- [ ] Phase 1 still requires FFI handle ownership/concurrency enforcement, OOM/panic policy, human dependency-license approval, branch protection, and integrated acceptance. Phases 2–6 and v1.0.0 remain unverified.

## Phase 1 unknown-symbol C snapshot failure regression (2026-12-12)
- [x] PR #112 merged after all six exact-head CI jobs passed on `18e66de55241825791b9dcbb7da7237466c58b40`; merge commit `3466bda4760d5b7d5608f271a988bfc3eb65f20a`.
- [x] Added regression asserting an unknown-symbol L2 snapshot returns -2 without overwriting initialized caller-owned C output.
- [ ] Require exact-head CI and patch review for this change before merging.
- [ ] Phase 1 remains blocked on enforceable FFI ownership/concurrency, OOM/panic policy, human license approval, branch protection, and integrated acceptance; Phases 2–6 and v1.0.0 remain unverified.

## Phase 1 FFI null-output recovery checkpoint (2026-12-13)
- [ ] Verify `ffi_null_snapshot_output_does_not_poison_engine_or_remove_orders` on exact PR head across Ubuntu, Windows, macOS and native C/C++ CI, then review before merging. This checks that a rejected null snapshot destination leaves a live resting order available for a subsequent successful snapshot and cancellation.
- [ ] Still outstanding: enforceable cross-thread handle ownership, release panic-abort and allocation failure policy, human dependency-license approval, branch protection and integrated acceptance. This test alone does not close Phase 1.

## Phase 1 rejected-capacity recovery checkpoint (2026-12-13)
- [x] Verified post-PR #114 `main` push workflow 49027638725 passed all six jobs; inspected Ubuntu execution logs.
- [x] Added regression for oversized C ABI ring capacities followed by successful creation, order submission, snapshot and cancellation on an independent valid handle.
- [ ] Require exact-head CI and review before merging this branch. This regression does not establish FFI thread safety or allocation-failure recovery.
- [ ] Phase 1 exit gates remain: enforceable FFI ownership/concurrency, OOM/panic-abort policy, human dependency-license approval, branch protection, and integrated acceptance. Phases 2–6 and v1.0.0 remain unverified.

## Phase 1 C ABI event-count saturation checkpoint (2026-12-13)
- [x] Verified PR #115 merged into `main` at `5a00b49889852b47c054c633e1e33db8954f62e0`; post-merge push run [49040112919](https://github.com/koushik4475/apex-match/actions/runs/49040112919) passed six jobs, with Ubuntu logs inspected.
- [x] Added unit regression for `ffi_event_count` at zero, one, `i32::MAX`, `i32::MAX + 1`, and `usize::MAX` to guard the C ABI against negative wrapping on oversized counts.
- [ ] Verify this PR's exact-head CI and review before merge; test coverage alone does not close Phase 1.
- [ ] Phase 1 gates remain: enforceable FFI handle ownership/concurrency, allocation-failure and panic-abort policy, human dependency-license approval, branch protection, integrated acceptance. Phases 2–6 and v1.0.0 release/deployment remain unverified.

## Phase 1 FFI L2 depth-boundary checkpoint (2026-12-13)
- [x] Verified PR #116 merged at `07617525d5eabe24947f275e9797b2122fa69d73`; post-merge push CI run [49051127347](https://github.com/koushik4475/apex-match/actions/runs/49051127347) passed six jobs.
- [x] Added a 51-distinct-bid-price-level C ABI regression asserting the 50-level L2 snapshot cap, descending best-price ordering, and preserved quantity/order-count fields.
- [ ] Require exact-head CI and review before merging this change; this test does not resolve FFI ownership/concurrency or memory allocation failure.
- [ ] Phase 1 exit gates remain: enforceable FFI ownership, allocation/panic-abort policy, dependency-license human approval, branch protection and integrated acceptance. Phases 2–6 and v1.0.0 remain unverified.


## Phase 1 ask-side depth boundary regression (2026-12-13)
- [x] Add independent C ABI integration regression for 51 distinct asks, checking that only the 50 best prices remain in ascending order with matching quantity and order count (`tests/ffi_ask_depth_cap_contract.rs`).
- [ ] Validate the exact PR head across Ubuntu, Windows, macOS, native C/C++ FFI, RustSec and canonical Cargo.lock checks; review the diff before merging.
- [ ] Phase 1 exit remains blocked on enforceable FFI ownership/concurrency, allocation-failure and panic-abort policy review, human dependency-license approval, branch protection and integrated acceptance evidence. Phases 2–6 and v1.0.0 remain unverified.


## Phase 1 malformed C ABI discriminant recovery (2026-12-13)
- [x] Add integration regression for each invalid order enum discriminant (side, order type, time-in-force, STP mode), asserting rejection without changing the existing book and successful subsequent valid submission (`tests/ffi_invalid_discriminant_recovery.rs`).
- [ ] Require exact-head CI on Ubuntu, Windows, macOS, C/C++ FFI, RustSec and lockfile comparison before merging this branch; review patch and logs.
- [ ] Phase 1 exit gates remain enforceable FFI ownership/concurrency, OOM and panic-abort policy review, human dependency-license approval, branch protection and integrated acceptance. Phases 2–6 and v1.0.0 remain unverified.
