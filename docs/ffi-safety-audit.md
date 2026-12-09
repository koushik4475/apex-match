# Phase 1 C ABI safety audit — 2026-12-09

Scope: `src/ffi.rs` exported constructors, destruction, submit, cancel, poll, and L2 snapshot. This is a **paper-trading-only** library. This audit records code-level findings, not production certification.

## Confirmed implementation contracts

- `apex_engine_create` returns a raw owning `MatchingEngine` allocation, or null. Zero capacity selects 65,536; values above 1,048,576 are rejected. Values within the bound can still exhaust memory.
- `apex_engine_destroy` consumes the unique owning pointer using `Box::from_raw`. A second destroy, a forged handle, or use after destroy is undefined behavior; null is accepted.
- Submit, cancel and poll create an exclusive `&mut MatchingEngine` from the caller's raw handle. The caller **must serialize all operations on each handle**, including destruction and snapshot reads. No locking or runtime handle registry enforces this contract.
- Submit dereferences the caller's order pointer before borrowing the engine. The order must be aligned, initialized, readable, stable for the call, and disjoint from the engine allocation. Invalid non-null pointers cannot be safely validated by a null check.
- Snapshot borrows the engine immutably and writes a caller-owned `ApexL2SnapshotC` on success. Its output must be aligned, writable, initialized and disjoint from the engine and other live Rust references. On null or missing-symbol errors, the output remains unchanged. On success, unused book levels are cleared.
- `catch_unwind` maps ordinary unwind panics to null or `-3` **only in unwind-enabled builds**. The release profile uses `panic = "abort"`: release panics terminate the process, and allocation failure can abort independently. Catching a panic also does not guarantee the engine's state remains consistent for reuse.

## Phase 1 release blockers

1. **Concurrency and ownership:** The C ABI exposes an opaque raw pointer without runtime synchronization or lifetime tracking. Document a single-owner, serialized-call integration policy; design and validate a guarded handle abstraction if cross-thread use is required. Do not attempt invalid-pointer or concurrent-aliased-pointer tests in-process: those operations invoke undefined behavior.
2. **Allocation failure:** The 1 Mi-entry capacity limit does not prove all accepted allocations succeed. Review ring-buffer, order-book, and snapshot allocations, and decide whether a fallible construction API is feasible. Never promise a recoverable null result for process-level OOM.
3. **Release panic policy:** Decide whether to retain fail-stop `panic=abort` with explicit process supervision or redesign unwind handling and post-panic engine poisoning. No safe continuation is currently established after an internal panic.
4. **Human dependency/license approval:** RustSec vulnerability scanning and a generated inventory do not constitute legal approval.
5. **Branch protection and integration evidence:** Verify repository rulesets/required checks with authorized access; each PR must pass all required jobs on its exact head before merge.

## Existing executable coverage and limits

CI covers C11/C++20 layout checks, native C/Rust linking, null pointers, enum discriminants, handle isolation, capacity bounds, snapshot buffer clearing, and symbol isolation (PR #90, exact head `c9f60d8a1149f57cb13a0a2b301e94d4756b0f8b`, run 48214862697). Those tests do not validate invalid pointers, aliasing, OOM, or abort recovery.

**Disposition:** Phase 1 remains **open**. Do not start a deployment or claim FFI safety based on this audit alone.
