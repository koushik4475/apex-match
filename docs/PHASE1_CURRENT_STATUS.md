# Phase 1 integration and CI acceptance checkpoint — 2026-12-14

This checkpoint supplements the historical entries in [ROADMAP.md](../ROADMAP.md). Older unchecked PR #23 notes are superseded by its documented merge; do not treat them as current pending PRs.

## Verified repository state at inspection
- `main`: `1b99eaad10ca618533e027d5dfad984a803657fc` (merged PR #122).
- Open pull requests: none at inspection.
- PR #122 reviewed head `84ab91083c2c96627a2cd2faa9598d2bf117c317` passed six jobs before merge (run 49146541967).
- **Post-merge main CI is NOT green**: [run 49153294991](https://github.com/koushik4475/apex-match/actions/runs/49153294991) failed. Ubuntu, Windows, native C/C++ FFI and RustSec succeeded; macOS was cancelled, and the canonical lockfile gate failed closed because `needs.test.result` was `abandoned`. This is not evidence of a lockfile mismatch.
- A rerun of the cancelled macOS job was requested; the result and dependent gate must be checked before marking main CI green.
- `main` branch protection was reported disabled at inspection; CI pass alone does not enforce merge restrictions.

## Follow-up verification — 2026-12-14
- **Recovered:** [post-merge main run 49153294991](https://github.com/koushik4475/apex-match/actions/runs/49153294991) now reports `success` after the macOS rerun; all six jobs, including canonical Cargo.lock comparison, succeeded on `main` SHA `1b99eaad10ca618533e027d5dfad984a803657fc`.
- **PR #123 exact-head CI:** [run 49159256394](https://github.com/koushik4475/apex-match/actions/runs/49159256394) succeeded with all six jobs on commit `196f39eada30355766342906157057605500af0a`.
- The earlier failure above is retained as an incident record, not the current CI state. CI recovery does not resolve remaining Phase 1 safety or administrative gates.

## Phase 1 exit checklist
- [x] Canonical tracked Cargo.lock and cross-platform locked CI established (PR #23 and follow-ups).
- [x] Native C ABI compile/link smoke coverage and several negative-input regressions integrated.
- [x] Obtain **six successful post-merge jobs** on the exact current main SHA; investigate cancellations instead of waiving the macOS or lockfile gate.
- [ ] Audit FFI handle ownership, use-after-free and concurrent access contract; add enforceable checks and native regression tests.
- [ ] Document and test allocation-failure and panic-abort boundaries; distinguish invalid-input rejection from general OOM recovery.
- [ ] Review generated dependency-license inventory with human sign-off; automated inventory is not legal approval.
- [ ] Enable required branch checks/protection through authorized repository administration, without bypasses.
- [ ] Complete integrated acceptance, reproducibility and threat review; record exact CI run and commit before Phase 1 exit.

## Release and safety guardrails
- Only virtual funds and simulated orders. No brokerage, real-money settlement, live custody or paid/public infrastructure.
- Do not merge pending, skipped, cancelled or failed required checks.
- Do not claim v1.0.0 released or deployed until a tagged build, smoke-tested deployment, acceptance sign-off and exact-SHA CI are verified.

## Current main verification — 2026-12-14
- PR #124 merged into `main` at `ce43536e5a51458a7f4ee51347dac6b296bd3eab`.
- [Post-merge CI run 49191474251](https://github.com/koushik4475/apex-match/actions/runs/49191474251) completed successfully for that exact SHA; all six jobs succeeded.
- Branch `main` was still reported **unprotected** by GitHub at inspection. This administrative gate remains open.
- Follow-up regression for repeated read-only L2 snapshots is proposed separately; do not count it as integrated until its own exact-head CI and merge are verified.

## Latest verified integration — 2026-12-14
- PR #126 merged at main SHA `22028ba597714a2278b37c279aeae90fd2936e71`.
- [Exact-main post-merge CI run 49226759766](https://github.com/koushik4475/apex-match/actions/runs/49226759766) succeeded: all six jobs passed (Ubuntu, Windows, macOS, native C/C++ FFI, RustSec, Cargo.lock comparison). Ubuntu job logs were inspected.
- GitHub reports `main` unprotected. Do not count the branch-protection gate as complete.
- Follow-up fresh-engine malformed-order recovery regression is proposed on a separate PR; it is **not integrated** until its exact-head CI passes and the PR merges.
- FFI handle safety, OOM/panic-abort boundaries, dependency-license sign-off and integrated acceptance remain open.

## Integration checkpoint — 2026-12-14 (PR #127)
- [x] PR #127 merged into main at `ab41ce98dfbfa94a37383f175973936de4f184d7` after exact-head six-job CI (run 49235248873).
- [ ] Post-merge main CI run [49243789795](https://github.com/koushik4475/apex-match/actions/runs/49243789795) initially failed closed: macOS cancelled, causing lockfile comparison to report `MATRIX_RESULT=abandoned`; Ubuntu, Windows, native C/C++ and RustSec succeeded. This is not a demonstrated lockfile mismatch. Requested a targeted macOS rerun; recheck its outcome and dependent comparison before closing this gate.
- [ ] Proposed C ABI regression verifies that missing-symbol L2 lookup leaves caller output untouched and that a subsequent successful lookup initializes it. Do not mark integrated until exact-head CI and merge.
- [ ] Remaining Phase 1 gates: enforceable FFI ownership/concurrency contract, OOM/panic-abort boundaries, human dependency-license sign-off, branch protection, integrated acceptance and threat review.

## CI incident follow-up — 2026-12-14 (PR #128, attempt 2)
- [ ] [PR #128 exact-head run 49265062773](https://github.com/koushik4475/apex-match/actions/runs/49265062773), head `1192bb1ca4c2febca63b107d8ba25fa171b2eeb0`, **remains failed** after the targeted macOS rerun: Ubuntu, Windows, native C/C++ FFI and RustSec succeeded; macOS is cancelled again. The macOS job API returned no step summaries, and the log download returned a missing-blob error; root cause is unverified.
- [ ] The dependent Cargo.lock gate reported `MATRIX_RESULT=abandoned` and failed before downloading/comparing lockfiles. This is correct fail-closed behavior, not proof of dependency drift. Do not change the gate to ignore macOS.
- [ ] [Post-merge main run 49243789795](https://github.com/koushik4475/apex-match/actions/runs/49243789795) also has a cancelled macOS job and dependent failed gate; current main SHA `ab41ce98dfbfa94a37383f175973936de4f184d7` is **not** six-check green. The earlier checked post-merge gate applies only to its explicitly cited historical SHA.
- [ ] Investigate GitHub-hosted macOS cancellation using Actions run/job details and runner availability; require a fresh full six-job success on the exact PR head and a post-merge main verification before closing these gates. Do not infer a code failure from an unstarted job.

## CI investigation — 2026-12-14 (PR #128, run 49285143571)
- [ ] [Exact-head workflow 49285143571](https://github.com/koushik4475/apex-match/actions/runs/49285143571) on `c703a96849d2e271320def38b1541637927f5f1e` finished **failure** after a targeted macOS retry. Ubuntu job `151679232327`, Windows `151679233070`, native C/C++ FFI `151679302784`, and RustSec `151679230911` succeeded. macOS job `151679229033` is cancelled with `steps: null`; its log endpoint returned `BlobNotFound` (404). No macOS test failure is established.
- [ ] Lockfile gate job `151689360842` failed at its first `MATRIX_RESULT=abandoned` guard. Checkout, artifact downloads, and lockfile comparison were **skipped**. Do not misdiagnose this as a dependency mismatch or relax the gate.
- [ ] **Next action:** investigate macOS hosted-runner cancellations/availability and obtain a fresh exact-head six-job success; then review and merge PR #128 only with SHA-guarded merge. Revalidate post-merge `main` independently. Repeated blind reruns without diagnostics are not an acceptance substitute.

## Integration checkpoint — 2026-12-14 (after PR #128)
- [x] PR #128 merged into main at `2ac5516c37e925625dbbb39d30683d1fc9dc50dc` after six successful exact-head checks in [run 49321467728](https://github.com/koushik4475/apex-match/actions/runs/49321467728). Earlier PR #128 pending notes above are historical, not current blockers.
- [ ] [Post-merge main run 49334491388](https://github.com/koushik4475/apex-match/actions/runs/49334491388) failed closed: Ubuntu, Windows, native C/C++ FFI and RustSec succeeded; macOS cancelled before recording steps; lockfile gate rejected `MATRIX_RESULT=abandoned` before comparing artifacts. The cancellation root cause remains unknown. This does not demonstrate Cargo.lock drift.
- [ ] Wrong-symbol C ABI cancellation regression proposed on a separate feature branch. Require exact-head six-job CI, review and merge before marking integrated.
- [ ] Phase 1 exit gates remain FFI ownership/concurrency contract, allocation/panic-abort boundary review, human license sign-off, branch protection, integrated acceptance and threat review.

## Integration checkpoint — 2026-12-15 (PR #129)
- [x] PR #129 merged at `a1c5f2e8055d727cc9f87ef0df1615838f68c3b4`, exact PR head `ce36a1c4ffc48f33a1573242b89ddde1e3c37547`. Wrong-symbol C ABI cancellation regression now covers bid, ask and simultaneous distinct-symbol books, with valid cancellation and repeated-cancel rejection.
- [x] [Exact-head workflow #49408532638](https://github.com/koushik4475/apex-match/actions/runs/49408532638) completed successfully after targeted macOS rerun: Ubuntu, Windows, macOS, native C/C++ FFI, RustSec and Cargo.lock gate all passed. Lockfile job executed 15 verification tests and confirmed identical SHA256 on all three platform lockfiles.
- [x] Independent post-merge `main` [workflow #49433935653](https://github.com/koushik4475/apex-match/actions/runs/49433935653) completed successfully on exact merge SHA `a1c5f2e8055d727cc9f87ef0df1615838f68c3b4`: Ubuntu, Windows, macOS, native C/C++ FFI, RustSec and canonical Cargo.lock comparison all passed.
- [x] PR #130 documentation head `12b15fdaee067f7b4b471f21f6f12971c831acd5` passed all six jobs in [workflow #49433972623](https://github.com/koushik4475/apex-match/actions/runs/49433972623). This subsequent checklist update requires a fresh exact-head check before merge.
- [ ] Phase 1 remains open: enforceable FFI ownership/concurrency, allocation and panic-abort review, dependency license sign-off, branch protection, integrated acceptance and threat review. Phases 2–6 and v1.0.0 release/deployment are not certified.


## Checkpoint — 2026-12-15 (after PR #132)
- [x] PR #132 merged at `343086250a92f5fecdbf5c3869e0d8a07799574a`, with independent-engine cancellation isolation regression.
- [ ] [Post-merge main workflow #49588945743](https://github.com/koushik4475/apex-match/actions/runs/49588945743) is **not green**: Ubuntu, Windows, C/C++ FFI and RustSec passed; macOS job `152700602454` cancelled with no steps, and the Cargo.lock comparison failed closed on the abandoned matrix. Do not count this as a lockfile mismatch or a successful post-merge acceptance run.
- [ ] New separate regression for malformed submission isolation across two live FFI handles is proposed on this feature branch. Require all six checks on its exact head, review, and merge before marking integrated.
- [ ] Phase 1 exit remains blocked on enforceable ownership/concurrency safety, allocation/panic-abort review, human dependency-license sign-off, authorized branch protection and integrated acceptance/threat review. No live trading or paid deployment is authorized.

## CI diagnosis — 2026-12-16 (PR #133)
- [ ] [Exact-head workflow #49626420207](https://github.com/koushik4475/apex-match/actions/runs/49626420207) on `96541b79ab2e378cc74f1ab349cdaed3a038a7cf` failed: Ubuntu and Windows both failed the new integration test at line 47 (expected 0, received -2). Native C/C++ FFI and RustSec passed; macOS was cancelled without steps; the lockfile gate failed closed due to the incomplete matrix.
- [x] Diagnosed the regression's incorrect expectation: after rejecting the malformed submission, no symbol book exists on the first handle; the documented snapshot API returns -2 for a missing symbol. A failed snapshot does not initialize output storage, so the test must not read it. Corrected the test in commit `6d4c7545b0382bafae18710bd842959a124c2899` without changing production behavior.
- [ ] Require all six successful jobs on the new exact PR head, including macOS and Cargo.lock, and complete review before merge. No merge/release claim until verified.
