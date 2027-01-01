# Phase 1 current exit gates (2026-12-17)

This checkpoint supplements historical ROADMAP.md entries; old unchecked items are not necessarily still open. **Paper trading with simulated funds only.** No production deployment or v1.0.0 release is verified.

## Verified integration
- [x] PRs #2, #3 and #4 merged historically; verify their exact behavior in regression tests before treating Phase 2 as complete.
- [x] Canonical Cargo.lock landed through PR #23 (merge `2be31fd5f7d067e27d238f216f7920d6667ce604`); locked cross-platform validation is part of CI.
- [x] PR #134 malformed FFI enum regression merged.
- [x] PR #135 existing-book malformed FFI regression merged.
- [x] PR #136 two-sided book and snapshot-sequence regression merged as `12ee72905bddd0a56775d97f59223527eebcbd93`.

## Immediate CI gate
- [x] Main push CI run [49763525822](https://github.com/koushik4475/apex-match/actions/runs/49763525822) passed all six jobs on exact SHA `12ee72905bddd0a56775d97f59223527eebcbd93` after the targeted macOS retry; Cargo.lock comparison passed.
- [x] Reviewed [nightly health run 49765544942](https://github.com/koushik4475/apex-match/actions/runs/49765544942): it failed closed while default-branch CI was queued; subsequent main CI passed. The health workflow itself has not been revalidated after that success.

## Integrated PR evidence (2026-12-17)
- [x] PR #137 merged as `fa6fa46baa603b986b82e1acdbfdab9f0a50b171` after all six checks passed on exact head `7f12969982fc` (Actions run 49796627394).
- [x] PR #138 merged as `a329d82e46f420ec94d88c1de46bd2121c4f620c` after all six checks passed on exact head `241c3abad8d6fcd0ad3c29f15b833e90a77feba2` (Actions run 49870524058). Public C ABI null/capacity regression is integrated.
- [ ] Post-merge `main` push CI [49940770470](https://github.com/koushik4475/apex-match/actions/runs/49940770470) on exact merge SHA `a329d82e46f420ec94d88c1de46bd2121c4f620c` failed closed: Ubuntu, Windows, native C/C++ FFI and RustSec passed; macOS was cancelled, causing dependent Cargo.lock comparison to fail. A targeted macOS rerun was accepted on 2026-12-17; final outcome remains unverified.
- [ ] PR #139 exact-head CI [49949745252](https://github.com/koushik4475/apex-match/actions/runs/49949745252) on `8509a0852e9e1aa84be6e5bf14492f45b3e1d71e`: Ubuntu, Windows, native FFI and RustSec passed; macOS job `153958345512` was cancelled and dependent lockfile comparison failed closed. Archived macOS logs returned `BlobNotFound` (HTTP 404); no source failure is established. Targeted rerun of that job was accepted on 2026-12-17; its outcome requires fresh verification.
- [ ] PR #139 previous exact-head run [50087483940](https://github.com/koushik4475/apex-match/actions/runs/50087483940) on `2220706e7f6f326719784edf92a8a1872e1a072e`: Ubuntu, Windows, native FFI and RustSec passed; macOS job `154470750737` cancelled with no recorded steps and archived logs HTTP 404 `BlobNotFound`. Cargo.lock job `154482268578` failed closed with `MATRIX_RESULT=abandoned`. The previous SHA is superseded by new FFI cross-symbol regression commit `c0322cfe3269e9033c324fc6aeba5abf10fdf245`; fresh exact-head CI is mandatory.
- [ ] Diagnose repeated macOS cancellation using job and runner metadata before modifying CI policy. Do not weaken matrix or lockfile gate to manufacture a green run.
- [ ] Confirm `main` branch protection: branch API reports `protected: false`; require authorized administration to establish enforceable required checks. This documentation change does not alter protection.


- [ ] PR #139 exact-head CI [50112350741](https://github.com/koushik4475/apex-match/actions/runs/50112350741) on `e2012d2d596b862a50c102eeeffbb418b68e37d5`: Ubuntu, Windows, native C/C++ FFI, and RustSec passed; macOS job `154512406492` was cancelled with no recorded steps; lockfile comparison job `154523471103` failed closed with `MATRIX_RESULT=abandoned` (confirmed in job logs). This is a matrix completion failure, not evidence of a Cargo.lock diff. Investigate macOS runner cancellation; do not weaken checks. This entry is historical after the next documentation commit; revalidate the new exact head.

- [x] PR #139 head `123e8f09f8f9ed41e72b43224285ceb1e7000fb8` passed all six jobs on [Actions run 50125438435](https://github.com/koushik4475/apex-match/actions/runs/50125438435): Ubuntu, macOS, Windows, native C/C++ FFI, RustSec and canonical Cargo.lock comparison. This resolves the *specific* cross-platform CI gate for that SHA; earlier cancellations remain historical and their cause unconfirmed.
- [ ] New regression commit `7f24ef10dd30c0dca608333b7b59ead144e6dee8` adds missing-symbol snapshot isolation coverage; require fresh exact-head CI before merge.

- [x] PR #139 head `7d99d6a6ba72b1ccff8c98797b9b2db938fc0e05` passed all six checks on [Actions run 50149088640](https://github.com/koushik4475/apex-match/actions/runs/50149088640) after macOS retry: Ubuntu, macOS, Windows, native C/C++ FFI, RustSec, and canonical Cargo.lock comparison. This is exact-head historical evidence, not approval for subsequent commits.
- [ ] New unknown-order cancellation L2 isolation regression `e07cdd0f8c4524206b3b3f7549e5a700adbc5706` requires fresh exact-head CI and review; no merge before acceptance.


- [ ] 2026-12-18: [PR #139 run 50182293133](https://github.com/koushik4475/apex-match/actions/runs/50182293133) on `0e04e59d87d6a0eee51858d809e70e600933dafc` still failed closed after repeated macOS cancellation (latest job `154819782499`, no steps); Ubuntu, Windows, native FFI, RustSec passed, while the dependent Cargo.lock matrix gate failed. No actual lockfile mismatch demonstrated. New regression `repeated_cancel_does_not_advance_surviving_book_sequence` checks that retrying a successful cancellation leaves a separate resting order and observable L2 sequence intact. Revalidate on the new exact PR head; do not merge without all checks and remaining Phase 1 reviews.


- [x] 2026-12-18: PR #139 exact head `72af3200104e500cd5b7841a5f7afa6dbf2699a3` passed **all six** jobs in [Actions run 50208684274](https://github.com/koushik4475/apex-match/actions/runs/50208684274): Ubuntu `154849260958`, macOS `154849260658`, Windows `154849260265`, native C/C++ FFI `154849260860`, RustSec `154849260776`, and canonical Cargo.lock comparison `154850794689`. Each job and its required acceptance steps concluded success. This validates the repeated-cancel regression at that exact SHA, but not future commits.
- [ ] PR #139 has no submitted reviews as of this checkpoint. Complete FFI contract and license acceptance, enforce required checks on main, and revalidate the final exact head before marking ready or merging.

## Phase 1 exit (all required)
- [ ] Audit FFI pointer ownership, lifetimes, aliasing, concurrency and invalid-handle contract; add focused native tests where executable, document caller preconditions for dangling pointers.
- [ ] Audit allocation failure, panic/unwind boundaries and overflow in optimized builds; verify no Rust panic crosses C ABI.
- [ ] Review complete resolved dependency license inventory and source texts under an explicit human-approved policy; retain evidence. Independently check security advisories.
- [ ] Audit public Rust/C API contracts, toolchain reproducibility, benchmarks and integration acceptance.
- [ ] Establish and verify enforceable main branch protection / required checks through authorized repository administration; never bypass protections.
- [ ] Record final integrated exact-SHA CI and acceptance evidence before Phase 2 sign-off.

## Later phases (not signed off)
- [ ] Phase 2: STP/FOK/IOC, order lifecycle, risk, atomic virtual balance reservations and settlement.
- [ ] Phase 3: checksummed durable event log, snapshots, deterministic replay, crash recovery.
- [ ] Phase 4: authenticated REST/WebSocket and optional simulated FIX, with authorization and idempotency.
- [ ] Phase 5: simulated wallet, portfolio/P&L, responsive UI/admin, audit and monitoring.
- [ ] Phase 6: security, load, reproducible release, rollback, deployment smoke tests and v1.0.0 sign-off.

Never claim a release or deployment from a green PR alone. No real-money routing or paid infrastructure.

## 2026-12-18 exact-head CI revalidation
- [x] PR #139 head `0a7bb6dede62a1773b84644c229fc96344f19767` completed all six jobs successfully after targeted macOS rerun in [Actions run 50216256100](https://github.com/koushik4475/apex-match/actions/runs/50216256100): macOS `154897702095`, Ubuntu `154897703313`, Windows `154897704004`, native C/C++ FFI `154897767300`, RustSec `154897768834`, Cargo.lock consistency `154898831440`. All recorded required steps succeeded, including release-profile tests, native smoke test, and lockfile comparison. Historical cancelled attempts do not invalidate this completed attempt.
- [ ] This documentation update creates a new PR head; obtain fresh exact-head CI before merge. No submitted PR reviews at the time of inspection.
- [ ] FFI code inspection: public raw-pointer functions document exclusive live handles, disjoint output buffers, and undefined behavior for forged/dangling handles. `catch_unwind` is present, but cannot recover from `panic=abort` or allocation aborts. These are documented limitations, not completed safety acceptance; independent review and native-contract tests remain required.

## 2026-12-18 rejected-order sequence regression
- [x] Exact head `c7654daccd0bbbe374198203b331530c2670c38a` passed all six jobs in [Actions run 50231341613](https://github.com/koushik4475/apex-match/actions/runs/50231341613), including Ubuntu, macOS, Windows, native FFI, RustSec and Cargo.lock comparison. This is historical evidence, not validation for the new changes.
- [ ] New fix moves L2 sequence increment after malformed-quantity, invalid-price and duplicate-ID checks in `src/orderbook/tree.rs`. `tests/ffi_rejected_order_sequence.rs` asserts rejected duplicate and zero-quantity submissions do not change a surviving book's sequence/depth, and the original order remains cancellable. Obtain six successful CI jobs on the exact final head and review semantic compatibility before merge.
- [ ] FFI safety, dependency-license review, independent review and enforceable main protection remain open; PR #139 stays draft.

## 2026-12-18 CI recovery on exact PR head
- [x] PR #139 exact head `428afc11e02bd296c3783249cba710e07d344351` completed [Actions run 50314961355](https://github.com/koushik4475/apex-match/actions/runs/50314961355) successfully after targeted macOS retry. All six jobs passed: Ubuntu `155240487129`, macOS `155240387733`, Windows `155240449331`, native C/C++ FFI `155240476063`, RustSec `155240388592`, and Cargo.lock comparison `155245917823`. Formatting, locked tests, release-profile tests, Clippy, native smoke and canonical lockfile steps passed. Earlier cancellations do not demonstrate a lockfile mismatch.
- [x] Current PR branch includes zero-price and zero-quantity cross-symbol L2 isolation regressions in `tests/ffi_rejected_order_cross_symbol.rs`.
- [ ] This documentation update changes the PR head: rerun all six jobs on the new exact SHA before considering merge.
- [ ] PR #139 remains draft with zero submitted reviews. Obtain independent FFI safety, dependency-license and PR review; establish enforceable main required checks. Do not merge or sign off Phase 1 before those gates.

## 2026-12-19 exact-head CI recovery
- [x] PR #139 head `9b0f876953c9a74f7b113f216ba37ac569eb9da4` passed all six jobs after macOS retry in [Actions run 50359917521](https://github.com/koushik4475/apex-match/actions/runs/50359917521): Ubuntu `155468012442`, macOS `155467918718`, Windows `155467922350`, native C/C++ FFI `155467921618`, RustSec `155467920690`, and Cargo.lock comparison `155472411327`. Each job and its recorded required steps concluded success. This validates the duplicate-ID cross-symbol regression on that exact head.
- [ ] Independent FFI ownership/panic/concurrency safety review, dependency-license review, and independent PR review remain required; no submitted reviews were present at inspection.
- [ ] Enforce required checks on `main` through authorized administration; no protection bypass. This documentation commit requires fresh exact-head CI before merge.

## 2026-12-19 final-head six-job CI evidence
- [x] PR #139 exact head `173f3e8777bb3f333f65d8cbb8eaf69b87efc467` passed all six required jobs after the macOS retry in [Actions run 50400881943](https://github.com/koushik4475/apex-match/actions/runs/50400881943): macOS `155583313882`, Ubuntu `155583315168`, RustSec `155583316304`, native C/C++ FFI `155583347775`, Windows `155583380199`, and canonical Cargo.lock comparison `155584132878`. Required formatting, locked tests, release-profile tests, Clippy, native ABI smoke, and cross-platform lockfile comparison steps succeeded.
- [ ] The successful CI run validates the above exact SHA only. This checklist update changes the head and requires fresh CI on its new SHA before merge.
- [ ] Independent FFI contract, dependency-license and PR reviews remain outstanding (zero submitted PR reviews on inspection); enforceable required checks on `main` are not established. Keep PR #139 draft and unmerged. Do not mistake historical macOS cancellations for a demonstrated Cargo.lock mismatch.

## 2026-12-19 latest validation checkpoint
- [x] PR #139 previous exact head `4b58d0792a07ca09a199ea29f90a75f47fd4c1b1`: [Actions run #50498158594](https://github.com/koushik4475/apex-match/actions/runs/50498158594) passed all six jobs (Ubuntu, macOS, Windows, native FFI, RustSec, Cargo.lock comparison); Ubuntu logs inspected.
- [ ] New exact head `55af99469176a15e6cd7a7ef0b39b24e3512ddea`: detect adjacent parenthesized SPDX groups without an operator, with three regression examples. CI not yet verified for this head; no merge until successful current-head checks and independent review.
- [ ] Human dependency-license decisions, independent FFI safety review, independent PR review, and enforceable main required checks remain outstanding. All funds simulated.

## 2026-12-20 exact-head CI and license parser checkpoint
- [x] PR #139 previous exact head `9aa487e84d6216e71c086ec93cc4497ab0af4199` passed all six jobs in [Actions run 50529584059](https://github.com/koushik4475/apex-match/actions/runs/50529584059): Ubuntu, macOS, Windows, native C/C++ FFI, RustSec and Cargo.lock consistency. macOS logs show successful locked tests, Clippy and benchmark compilation.
- [ ] New commits `4e34ef6e93c0a78bc018c622417e683db09e41a5` and `2af231d8d5873d51218581ac00575ba448036d7b` conservatively flag additional invalid SPDX punctuation and extend regression tests. Obtain full exact-head CI; the previous green run does not validate these changes.
- [ ] PR #139 remains draft without independent reviews. Human license acceptance, FFI safety review, and enforceable required checks on main remain mandatory before merge. No release or deployment authorized.

## 2026-12-20 exact-head CI recovery and identity regressions
- [x] PR #139 exact prior head `3882e69b1abdab4b58c1765952760051955eec4a` passed all six jobs in [Actions run 50547109739](https://github.com/koushik4475/apex-match/actions/runs/50547109739): Ubuntu, macOS, Windows, native C/C++ FFI, RustSec and Cargo.lock comparison. Inspected Ubuntu logs: license tests, locked Rust tests, release regressions, Clippy and benchmark build succeeded.
- [x] Commit `dcf56e811c9fd1b1479ad0cdc99d33f01c91a068` adds regression tests ensuring missing/null source and changed license metadata cannot disguise duplicate dependency identities. This is test-only; it does not approve licenses.
- [ ] Verify all six jobs on the exact final PR head after this documentation change. Keep PR #139 draft and unmerged until independent FFI safety review, human dependency-license acceptance, independent PR review and enforceable required checks on main. Paper trading with simulated funds only.

## 2026-12-20 Unicode identity audit checkpoint
- [x] PR #139 previous exact head `fca040fc14eb9a5636d8cf9b607e95693829e3bc` passed all six jobs in [Actions run 50553428383](https://github.com/koushik4475/apex-match/actions/runs/50553428383): Ubuntu, macOS, Windows, C/C++ FFI, RustSec and Cargo.lock. Ubuntu logs show tests, Clippy and benchmark compilation succeeded.
- [ ] New commits `1c44d48e1d035f37f8489945576e2a2d11b5e41f` and `a6cab5c0fb381ea6ca077b9d86e1e018b937200e` reject ambiguous Unicode whitespace in package identity fields and add regression tests. Require new exact-head CI before merge; earlier success is not transferable.
- [ ] Still require independent FFI contract review, human license approval, independent PR review and enforceable required checks on main. Remain draft; no bypass, deployment or real-money functionality.

## 2026-12-20 CI and identity-regression checkpoint
- [x] PR #139 exact head `ab570ca71c8bdd472162608ed95ea31bcce1e722` passed all six jobs in [Actions run 50569813668](https://github.com/koushik4475/apex-match/actions/runs/50569813668): Ubuntu, macOS, Windows, native C/C++ FFI, RustSec, and Cargo.lock comparison. Ubuntu job `156038874924` logs confirm locked tests, release-profile regressions, Clippy, and benchmark compilation.
- [ ] New regression on head `75760f6a63262e471796f06a2450ef4be2770529` verifies tab and carriage-return characters cannot disguise dependency identity fields. This head requires fresh six-job CI; previous success is not transferable.
- [ ] PR #139 remains draft, without submitted independent reviews. FFI contract review, human dependency-license acceptance, and enforceable main required checks remain open. Do not merge until all gates pass.

## 2026-12-20 SPDX WITH syntax checkpoint
- [x] Prior exact PR head `d0f1d1e101f579cf38aa49a00b9a259b78fc701e` passed all six jobs in [Actions run 50580496694](https://github.com/koushik4475/apex-match/actions/runs/50580496694). Inspected Ubuntu job `156073181722` logs, including successful benchmark compilation.
- [x] Commits `714bd4c438557a29c3942ee40e12974cb232fc9f` and `1cb922aa2b8f4d2e1fd7d23635acfa191d8ed34c` flag invalid parenthesized SPDX WITH exception identifiers and add regression coverage. Valid `WITH Classpath-exception-2.0` remains covered by existing positive tests. This is a conservative human-review flag, not license approval.
- [ ] Require all six CI jobs on the final current PR head after this checkpoint; previous success is not transferable. Independent FFI safety review, human license acceptance, independent PR review and enforceable required checks on main remain open. Keep PR #139 draft and unmerged. Simulated funds only.

## 2026-12-20 latest CI and SPDX parser regression
- [x] PR #139 exact previous head `aa53802856727a20731e41184f0f057bc34d88b7` passed all six jobs in [Actions run 50601684502](https://github.com/koushik4475/apex-match/actions/runs/50601684502): Ubuntu, macOS, Windows, native C/C++ FFI, RustSec and Cargo.lock comparison. Ubuntu logs and job steps inspected.
- [ ] New commits `7076693e8e5d90d7a418f6757782a0b461c2b07e` and `3a45a578bbcc4693b77b16dab115196059ab288f` reject SPDX operators joined directly to an opening group and add focused regression coverage. Require fresh six-job CI on the latest exact head and independent review before merge.
- [ ] Phase 1 still requires independent FFI safety and human license review plus enforceable main required checks. PR #139 remains draft. No release or deployment is claimed.

## 2026-12-20 latest checkpoint
- [x] PR #139 previous exact head `54735407a4ffda0b50a77fbc2c4667188391b025` passed all six GitHub Actions jobs in [run 50607389862](https://github.com/koushik4475/apex-match/actions/runs/50607389862), including Ubuntu, macOS, Windows, native C/C++ FFI, RustSec and Cargo.lock consistency. Ubuntu job logs were inspected.
- [ ] Commits `9f3e9fda959db44211787dbb4673b248efe1e5ea` and `0cead2d0f2fc5130be53ebd43a1b1a567f7164e0` reject invisible Unicode/control characters in license-file paths and add regression tests. Obtain fresh exact-head CI; these commits are not yet validated by Actions.
- [ ] Independent FFI and dependency-license acceptance, independent PR review and enforceable required checks on `main` remain mandatory. PR #139 must stay draft and unmerged until these gates are met.

## 2026-12-20 invalid Unicode surrogate evidence checkpoint
- [x] PR #139 exact previous head `b57d1a5635626b527f974144c9a8fc4db4e69189` passed all six jobs in [Actions run 50613168455](https://github.com/koushik4475/apex-match/actions/runs/50613168455): Ubuntu, macOS, Windows, native C/C++ FFI, RustSec and canonical Cargo.lock comparison. Ubuntu logs confirmed benchmark compilation.
- [ ] Commits `5ad87fef674c475b9f3b2762042711d351778bfb` and `903c9b1aea4f59732008a43b4fc51cdb61245d89` reject lone UTF-16 surrogate code points in dependency identities, license-file evidence and SPDX expressions, with regression tests. Fresh exact-head CI is required; prior success does not cover these changes.
- [ ] Independent FFI safety review, human license acceptance, independent PR review and enforceable required checks on `main` remain outstanding. PR #139 stays draft and unmerged; paper funds only.

## 2026-12-20 exact-head CI and evidence-path regression
- [x] PR #139 head `1fd6fcda48b7f734cb4072dbcb513f2b9898c5e7` passed all six jobs on [Actions run 50630902214](https://github.com/koushik4475/apex-match/actions/runs/50630902214): Ubuntu, macOS, Windows, native FFI, RustSec and Cargo.lock comparison. Ubuntu logs confirmed Clippy and benchmark compilation. This success is historical after the next commits.
- [ ] Commit `133223a52d128ac0ea7ca7102ce62595a2f00f3e` rejects blank non-null `license_file` evidence even when SPDX text is valid; commit `67d95ca081e6bee630aa89f09ac8402337d77c8a` adds regression tests for empty/whitespace-only paths. Require fresh exact-head six-job CI before merge.
- [ ] Independent FFI safety review, human license-inventory acceptance, independent PR review, and enforceable required checks on `main` remain outstanding. Keep PR #139 draft; simulated funds only.

## 2026-12-20 canonical Unicode inventory identity regression
- [x] [PR #139 previous exact-head CI run #50636925960](https://github.com/koushik4475/apex-match/actions/runs/50636925960) passed all six jobs on `ccf11e49b8767ea340342b6b745b610c8b849358`; Ubuntu job logs inspected.
- [ ] New commits `fbede8366923143e5d1155782bacd017e25f4eab` and `96aec8b77ea19411452c537b8efbd627a78f404c` normalize inventory identity fields to NFC for duplicate detection and test NFC/NFD variants. Require fresh exact-head CI before acceptance.
- [ ] Independent FFI safety and dependency-license review, independent PR review, and enforceable required checks on main remain mandatory. Do not merge or release based on historical CI.

## 2026-12-20 license inventory JSON integrity checkpoint
- [x] Previous exact PR head `000d8ad8da33eaf2e4406b6b2baa514d35db2cd2`: [Actions #50649543219](https://github.com/koushik4475/apex-match/actions/runs/50649543219) completed successfully with all six jobs (Ubuntu, macOS, Windows, native FFI, RustSec, Cargo.lock consistency).
- [x] Reject duplicate keys in raw JSON inventory objects before `review()`: repeated `name`, `license` or `source` fields must not silently overwrite earlier evidence. Add regression cases and a valid-input control.
- [ ] Revalidate the latest exact PR head after these changes with all six jobs; independently review the code and FFI/license evidence before merge.
- [ ] Main required-check protection and human license approval remain outstanding. Paper trading only; no release or deployment.

## 2026-12-20 non-finite JSON inventory integrity checkpoint
- [x] PR #139 prior exact head `f83318c22d46ef6a6caeb086196c370b1ecd540a` passed all six jobs in [Actions run 50655942181](https://github.com/koushik4475/apex-match/actions/runs/50655942181); Ubuntu job logs show successful Clippy and benchmark compilation. This is historical evidence only.
- [ ] New parser hardening rejects nonstandard `NaN`, `Infinity`, and `-Infinity` JSON constants instead of accepting Python decoder extensions; regression tests cover inventory fields. Verify six-job CI on the new exact head before merge.
- [ ] Independent FFI review, human dependency-license approval, independent PR review, and enforceable required checks on `main` remain outstanding. Do not merge or release based on parser tests alone.

## 2026-12-21 nested JSON evidence integrity regression
- [x] Previous exact head `2f45fd22d62fc9e994fe5e5bc53a40d5a2af80d6` passed all six CI jobs in [Actions run #50663290554](https://github.com/koushik4475/apex-match/actions/runs/50663290554). Ubuntu job logs confirm Clippy and benchmark compilation.
- [ ] Commit `dcf6849611ee57f1fc979d0fe6a32f895db53a39` adds nested-object and nested-array regression coverage for duplicate JSON keys and non-finite JSON constants, ensuring the decoder fails closed at every depth. Re-run the complete six-job matrix on the new exact head.
- [ ] Independent FFI ownership/safety review, human dependency-license acceptance, independent PR review, and enforceable required checks on `main` remain outstanding. Keep PR #139 draft and unmerged. Simulated funds only.

## 2026-12-21 audit checkpoint
- [x] PR #139 prior head `e8052dd0e203e7523f231c918813d4ddd1057036` passed all six jobs in [Actions run 50669091729](https://github.com/koushik4475/apex-match/actions/runs/50669091729); Ubuntu job logs inspected. Historical evidence only.
- [ ] Commits `41c252568fd7c19c7353c6cce9d44599169cc98d` and `79ae4d27417685430237ec45209e8ab68a8d3617` reject canonically equivalent JSON object keys and add nested regression tests. Require fresh six-job CI on final head, human license acceptance, independent FFI review, independent PR review and required branch checks before merge.

## 2026-12-21 numeric JSON overflow regression
- [x] [Actions run 50675370747](https://github.com/koushik4475/apex-match/actions/runs/50675370747) passed all six jobs on exact prior head `85d4eb2acf432cf1ada096b236ac8645d6cf29a4`; Ubuntu job logs confirmed benchmark compilation.
- [ ] New commits `ff5f83484baf2c34e28e3fab2e4aa6b389c51d97` and `e07dba882d9def10622285b05098e5a6c2ff9e7b` reject JSON exponent-overflow floats (e.g. `1e999`) that Python otherwise silently converts to infinity, with nested-object/array regressions and a finite-number control. Await six-job CI on final documentation head.
- [ ] Still require independent FFI safety and dependency-license human reviews, independent PR approval and enforceable `main` required checks. Remain draft and unmerged; simulated funds only.

## 2026-12-21 JSON numeric underflow checkpoint
- [x] Previous PR #139 head `7e113a32ed324dba150fb968f5953f32d99376d1` passed six jobs in [Actions run 50687802151](https://github.com/koushik4475/apex-match/actions/runs/50687802151); Ubuntu job logs inspected.
- [ ] Commit `70cbee0c15d152295b07e0d5dfaaf7f5e88fe240` rejects nonzero JSON numeric values silently underflowing to floating-point zero; commit `1d403b2e1db0f8b3a520c9764a04c741b4f1b0fe` adds nested-object/array regressions and exact-zero control. Require fresh six-job CI on the final exact head.
- [ ] Independent FFI safety review, human dependency-license acceptance, independent PR review, and enforceable required checks on `main` remain outstanding. Keep PR #139 draft/unmerged; simulated funds only.

## 2026-12-21 Phase 1 audit checkpoint
- [x] [PR #139 CI run 50694456562](https://github.com/koushik4475/apex-match/actions/runs/50694456562) passed all six jobs on exact prior head `ca72e19f88a0261e585df63ced0232b7d4851f32`: Ubuntu, macOS, Windows, C/C++ FFI, RustSec and Cargo.lock comparison. Ubuntu steps included locked tests, license inventory tests, release-profile checks, Clippy and benchmark build. This is **prior-head evidence**, not approval of subsequent commits.
- [ ] New parser fix `b7545ba9105cd03204dbc38a2603ad48edde8251` rejects blank and whitespace-padded JSON object keys, preventing inventory evidence fields from masquerading as unknown metadata. Regression commit `6e1e697f351aaaa36703954161c55b5f12ca6a2b` exercises top-level and nested arrays. Require fresh six-job CI on the final exact head.
- [ ] Independent FFI contract review, human license acceptance, independent PR review and enforceable required checks on `main` remain mandatory. Keep PR #139 draft and unmerged until all gates are satisfied. Paper-trading only; no v1.0.0 release or deployment is verified.

## 2026-12-21 identity-evidence checkpoint
- [x] PR #139 previous head `037b6cd3ea8abbbf5e4b2b5e1db6958c4a4e150c` passed all six jobs in [Actions run 50700620299](https://github.com/koushik4475/apex-match/actions/runs/50700620299); Ubuntu job logs confirmed tests, Clippy and benchmark compilation. This success does **not** validate later commits.
- [ ] New parser and regression commits `2cb595938e7cd40ff051a3c99affdfda5b723d84` and `8ae836dec5a47d3709f1916a4fd55e189eef355b` reject padded name/version/source fields even in single-entry inventories; valid clean identity remains accepted. Require complete CI on final head.
- [ ] Keep PR #139 draft until independent FFI and dependency-license acceptance, independent PR review, and enforceable required checks on `main` are verified. No merge or release without those gates.

## 2026-12-21 CI regression and repair
- [x] Inspected PR #139 exact head `d15d932ddb3213b73acd7b63236584ef2f41df51`: [Actions run #50707362469](https://github.com/koushik4475/apex-match/actions/runs/50707362469) failed Ubuntu license-report tests (8 assertion failures); macOS, Windows, native FFI and RustSec passed; dependent Cargo.lock acceptance failed closed. This was **not** evidence of a Cargo.lock mismatch.
- [x] Reordered dependency identity validation to preserve unsafe Unicode/control-character diagnostics ahead of padding checks; updated whitespace-duplicate regression to expect fail-closed padded-identity rejection. Corrected Python tab-character classification in a follow-up commit.
- [ ] Run full six-job CI on the latest PR head, inspect logs and review correctness before merge. No independent FFI/license approval or main required-check protection is established. PR #139 remains draft and unmerged.

## 2026-12-21 license-file evidence validation
- [x] Previous PR #139 exact head `6443f48c8e38baa79c49a8f4316aa2214e35f14d` passed six jobs in [Actions run #50714390100](https://github.com/koushik4475/apex-match/actions/runs/50714390100); Ubuntu job logs show successful tests, Clippy and benchmark compilation.
- [ ] New focused regression rejects leading/trailing whitespace in `license_file` paths without rejecting embedded spaces. Unsafe-character diagnostics retain precedence. Changes: `2ab28dea`, `0aa060cc`, `4b80e86b`. Require six-job CI on the exact new head before merge.
- [ ] Human dependency-license acceptance, independent FFI contract and PR reviews, and enforceable required checks on `main` remain outstanding. No release or deployment authorized.

## 2026-12-21 exact-head CI acceptance checkpoint
- [x] PR #139 head `751f770d4dd8619bc535f74a1d3041bd945dade6` passed all six jobs on [Actions run 50820931350](https://github.com/koushik4475/apex-match/actions/runs/50820931350): Ubuntu, macOS, Windows, native C/C++ FFI, RustSec and canonical Cargo.lock comparison. Ubuntu logs confirm benchmark compilation. This validates this exact SHA only.
- [ ] Independent FFI ownership, lifetime, aliasing, invalid-pointer, concurrency and panic-boundary safety review remains required.
- [ ] Human approval of resolved dependency-license inventory and independent PR review remain required; automated RustSec success is not license approval.
- [ ] Enforceable required checks and main branch protection still require authorized verification/configuration. Keep PR #139 draft until all gates are met.
- [ ] This documentation update itself creates a new head and requires fresh six-job CI before merge. Do not treat the prior successful run as validation of the new head.


## 2026-12-30 current authenticated verification
- [x] Re-read default branch: `main` is `a329d82e46f420ec94d88c1de46bd2121c4f620c`. PR #139 remains the only open PR, draft, head `611739f0e3d5db431f959c5b7c6019354188278d`, base `a329d82e46f420ec94d88c1de46bd2121c4f620c`. The PR description's older head reference is stale and must not be used as current evidence.
- [x] Re-read exact-head PR Actions run [50924135947](https://github.com/koushik4475/apex-match/actions/runs/50924135947): Ubuntu, Windows, native C/C++ FFI and RustSec succeeded; macOS job `162820801501` concluded `cancelled`; Cargo.lock comparison job `162829521477` failed. Archived logs for these two jobs returned HTTP 404 `BlobNotFound`, so the macOS cancellation cause and lockfile comparison detail cannot be recovered from those archived logs. The lockfile failure is not evidence of a content mismatch; the job is matrix-gated.
- [x] Inspected nightly health run [52444695529](https://github.com/koushik4475/apex-match/actions/runs/52444695529) on main. Its log confirms the monitor failed because workflow ID `388163874` had no successful latest default-branch run; it does not identify the underlying CI run's cause. The monitor correctly fails closed rather than reporting health.
- [ ] Obtain a fresh successful full six-job run on the exact current PR head. Do not infer success from earlier SHAs or rerun acceptance.
- [ ] Resolve FFI independent review, human dependency-license approval, independent PR review and enforceable main required checks. Branch-protection administration has not been independently verified; do not bypass it.


## 2026-12-30 11:50 IST authenticated rerun checkpoint
- [x] Re-read GitHub repository metadata and refs: default branch `main` remains `a329d82e46f420ec94d88c1de46bd2121c4f620c`; PR #139 is the only open PR, base is that main SHA, and its current head is `e7aab2d4d1d18f5950a13f0e2eda23ea916d2b51`. PR #139 remains draft/open/unmerged with zero submitted reviews. PR #2, #3 and #4 are recorded as merged in the repository roadmap; Phase 2 is not signed off.
- [x] Fetched the complete latest PR workflow run [52653802654](https://github.com/koushik4475/apex-match/actions/runs/52653802654), attempt 5, on exact head `e7aab2d4d1d18f5950a13f0e2eda23ea916d2b51`. Ubuntu, Windows, native C/C++ FFI and RustSec passed. macOS job `163050316434` was cancelled with no recorded steps. Dependent Cargo.lock job `163056753946` failed at its explicit matrix guard with `MATRIX_RESULT=abandoned`; artifact download and comparison steps were skipped. Its full log was inspected. This is not a demonstrated lockfile content mismatch.
- [x] The 30-day platform artifact retention change is present in this PR head, but cannot cure a cancelled macOS runner. Do not describe retention as the cause of this latest cancellation. The macOS job log endpoint returned HTTP 404 `BlobNotFound`, and the job exposes no steps; the cancellation initiator/reason is therefore unknown.
- [x] Re-read current main push run [49940770470](https://github.com/koushik4475/apex-match/actions/runs/49940770470) for exact main SHA `a329d82e46f420ec94d88c1de46bd2121c4f620c`; its overall conclusion remains failure. No newer push run was returned for this exact main SHA.
- [ ] Obtain a successful macOS execution and complete six-job run on the exact current PR head. Preserve all platform and comparison gates; do not infer a pass from rerun acceptance.
- [ ] Independent FFI safety review, human dependency-license approval, independent PR review, and authorized enforceable main required-check protection remain outstanding. Keep PR #139 draft and unmerged.
- [ ] Correct any older current-head references above when they are superseded; historical run records remain historical evidence only.


## 2026-12-30 12:50 IST exact-head CI success
- [x] Re-read repository metadata and PR search: default branch `main` remains `a329d82e46f420ec94d88c1de46bd2121c4f620c`; PR #139 is the sole open PR, base is main, current head before this checkpoint is `11df432e0f08cfb9525a623aa901713cc113ed0f`, and it remains draft/open/unmerged. PR #139 has zero submitted reviews. PRs #2, #3 and #4 remain merged.
- [x] Fetched workflow run [52693911885](https://github.com/koushik4475/apex-match/actions/runs/52693911885) for exact PR head `11df432e0f08cfb9525a623aa901713cc113ed0f`: all six jobs succeeded — Ubuntu `163076995690`, macOS `163076995547`, Windows `163076995667`, native C/C++ FFI `163076995272`, RustSec `163076995587`, and Cargo.lock comparison `163082467744`. Inspected the lockfile job log: all three platform artifacts downloaded, the 15 checker unit tests passed, and all three lockfiles had identical SHA-256 `f93af9182f0dc6704a985baf94a35aca320e2d02be2d3c27801e9839da4dceb6`. macOS locked tests, release-profile tests, Clippy and benchmark compilation passed; Ubuntu ran the dependency-license inventory/report and release checks; RustSec audit passed.
- [x] This resolves the prior cancelled-macOS/matrix-abandoned issue for the exact SHA above. It does not retroactively change earlier failed runs and does not validate a subsequent documentation commit.
- [ ] This checkpoint changes the PR head. Require fresh six-job exact-head CI on the resulting commit before merge.
- [ ] Independent FFI ownership/lifetime/aliasing/concurrency and panic/abort review, human review of the resolved license inventory and license texts, independent PR approval, and authorized enforceable main required-check protection remain outstanding. Keep PR #139 draft and unmerged.
- [x] Main remains at `a329d82e46f420ec94d88c1de46bd2121c4f620c`; its latest returned push run `49940770470` remains failed. No newer push run was returned for that SHA. PR CI success is not a post-merge main CI result.


## 2026-12-31 07:52 IST automation checkpoint
- [x] Fresh connected-GitHub inspection confirms repository default branch `main`; current main SHA is `a329d82e46f420ec94d88c1de46bd2121c4f620c`. PR #139 is the only open PR, draft/unmerged, head `aa4c08abd4844554ed5ebab7b9e48fc5df2bca28`, base equal to main. Its current metadata reports zero submitted reviews; the reviews endpoint returns an empty array. PRs #2, #3 and #4 are closed/merged (merge commits respectively `732228505c10dd2536d448314f5d814324d0bb96`, `e90f3664d3ce6a9950ddcbc55efe7f87e98bbc51`, and `0564cd9a7819735c18cab9138bd048517f385928`).
- [x] Re-fetched main push run [49940770470](https://github.com/koushik4475/apex-match/actions/runs/49940770470), attempt 6, for main SHA above. Five jobs succeeded; comparison job `163438628467` failed. Its raw log downloaded Ubuntu artifact `18252193670` and macOS artifact `18180882756`, ran all 15 checker tests successfully, then failed because the Windows lockfile was absent. The Windows producer job `163438711331` passed in the earlier producer execution recorded by this run; the consumer log itself does not establish the precise deletion event.
- [x] Verified the main workflow currently retains platform lockfile artifacts for 7 days, license inventory for 30 days, and security candidate artifacts for 7 days. The PR #139 workflow changes the platform lockfile retention to 30 days; this is a targeted retention correction, not a fix for an independently established Cargo.lock content mismatch.
- [x] Re-fetched PR #139 run [52702277109](https://github.com/koushik4475/apex-match/actions/runs/52702277109) for exact head `aa4c08abd4844554ed5ebab7b9e48fc5df2bca28`. All six jobs passed. Raw comparison log downloaded all three artifacts, passed 15 checker tests, and confirmed identical extracted Cargo.lock SHA-256 `f93af9182f0dc6704a985baf94a35aca320e2d02be2d3c27801e9839da4dceb6` on Ubuntu, Windows and macOS.
- [ ] This checkpoint changes the PR head and therefore requires a fresh six-job run on the resulting exact commit before any merge consideration. Prior run #52702277109 validates only its recorded head, not this documentation commit.
- [ ] Independent FFI ownership/lifetime/aliasing/concurrency and panic/abort review; human dependency-license inventory and source-license review; independent PR approval; authorized enforceable main required-check protection; and successful fresh integrated main push CI remain open. Keep PR #139 draft and unmerged. Phases 2–6 and v1.0.0 release/deployment remain unverified.


## 2026-12-31 13:51 IST — main CI attempt 7 and nightly-health diagnosis
- [x] Fresh GitHub API inspection: `main` remains `a329d82e46f420ec94d88c1de46bd2121c4f620c`; PR #139 is the only open PR, draft/unmerged, head `3b38d06e5aee94548192e96a6d5ca43d8bd4019f`, base main. Review submissions and review threads are both empty. PRs #2/#3/#4 are merged (merge commits `732228505c10dd2536d448314f5d814324d0bb96`, `e90f3664d3ce6a9950ddcbc55efe7f87e98bbc51`, `0564cd9a7819735c18cab9138bd048517f385928`).
- [x] Re-fetched PR Actions run [52885863729](https://github.com/koushik4475/apex-match/actions/runs/52885863729), attempt 3, for exact head `3b38d06e5aee94548192e96a6d5ca43d8bd4019f`. All six jobs succeeded: macOS `163774203467`, RustSec `163774204914`, Windows `163774206160`, C/C++ FFI `163774255001`, Ubuntu `163774264730`, and lockfile comparison `163775080325`. The comparison passed all 15 checker tests and all three platform files had identical SHA-256 `f93af9182f0dc6704a985baf94a35aca320e2d02be2d3c27801e9839da4dceb6`.
- [x] Re-fetched main push run [49940770470](https://github.com/koushik4475/apex-match/actions/runs/49940770470), attempt 7, exact main SHA above. Ubuntu, Windows, macOS, native FFI and RustSec jobs succeeded; lockfile comparison job `163848888650` failed at the actual comparison step. Its raw log downloaded only Ubuntu and macOS lockfile artifacts, ran 15 checker tests successfully, then reported `Missing lockfile artifact for windows-latest`. This is an artifact-presence failure, not a demonstrated lockfile content mismatch.
- [x] Inspected the run's artifact inventory: a new Ubuntu lockfile artifact exists (ID `18311778528`), the listed macOS lockfile artifact is older (ID `18180882756`), and no Windows lockfile artifact is listed. Although the Windows job's step summary reports its upload step successful, the consumer run cannot retrieve a Windows artifact. Investigate upload/retention/retry-attempt artifact provenance; do not infer an artifact upload from the step summary alone.
- [x] Inspected nightly repository health run [52881873279](https://github.com/koushik4475/apex-match/actions/runs/52881873279), job `163712317017`. Its only failure is the monitor detecting workflow `388163874` (Apex-Match CI) has no successful latest default-branch run; the monitor is correctly reflecting the unresolved main CI failure, not an independent code failure.
- [ ] Main branch remains unprotected (`protected=false`, required-check enforcement `off`). Obtain authorized protection configuration; do not bypass.
- [ ] Independent FFI safety review, human dependency-license approval, independent PR approval, and successful integrated main CI remain outstanding. Keep PR #139 draft and unmerged. This documentation update requires fresh six-job exact-head CI before any merge consideration.


## 2027-01-01 08:53 IST — rerun recovery and exact-head confirmation
- [x] Re-fetched PR #139 metadata: still open/draft/unmerged, base main at `a329d82e46f420ec94d88c1de46bd2121c4f620c`, head `fa9ba4cd4b050258aac4f8bb0380a98815b481dc`. No submitted reviews or inline review threads are present.
- [x] Re-fetched workflow run [53061707190](https://github.com/koushik4475/apex-match/actions/runs/53061707190), latest attempt. All six jobs now conclude success: macOS `164352888668`, native C/C++ FFI `164352890124`, RustSec `164352890275`, Windows `164352932502`, Ubuntu `164352932882`, and Cargo.lock comparison `164354138497`. The previously abandoned macOS job was recovered; dependent comparison is no longer failing closed.
- [x] Inspected raw RustSec log for job `164352890275`: audit completed successfully with no vulnerability failure, but still reports three allowed yanked warnings for serde, serde_core and serde_derive 1.0.229. Dependency trees include direct serde plus serde_json/tinytemplate/Criterion paths. This remains a dependency-hygiene gate, not a vulnerability finding.
- [x] Inspected raw lockfile comparison log for job `164354138497`: all three artifacts downloaded, all 15 checker tests passed, and Ubuntu/Windows/macOS Cargo.lock SHA-256 values were identical: `f93af9182f0dc6704a985baf94a35aca320e2d02be2d3c27801e9839da4dceb6`.
- [ ] The successful run validates the PR head recorded by GitHub for run 53061707190; do not infer that any later commit is validated. Verify run's head SHA before using it as exact-head acceptance.
- [ ] Generate any Serde lockfile remediation with Cargo in a reproducible build environment; GitHub contents-only editing cannot safely regenerate Cargo.lock or verify resolver compatibility. Do not hand-edit lockfile metadata/checksums.
- [ ] Independent FFI safety review, human dependency-license review, independent PR approval and authorized enforceable main branch protection remain outstanding. Keep PR #139 draft/unmerged. Phase 1 is not signed off; phases 2–6 and v1.0.0 release/deployment remain unverified.
- [ ] Reconcile the older main push run [49940770470](https://github.com/koushik4475/apex-match/actions/runs/49940770470) against its latest attempt and raw lockfile comparison log before declaring main CI green; the existing historical checkpoint records a missing Windows artifact in attempt 7.
