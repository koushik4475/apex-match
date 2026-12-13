//! The public C ABI must reject untrusted ring capacities before allocation.
//! This also exercises recovery after a rejected create request.
use apex_match::ffi::{apex_engine_create, apex_engine_destroy};

#[test]
fn ffi_rejects_oversized_ring_capacity_and_recovers() {
    const MAX_CAPACITY: usize = 1 << 20;

    // Both inputs must be rejected without attempting next_power_of_two
    // or allocating a ring buffer. In particular usize::MAX must not wrap.
    assert!(apex_engine_create(MAX_CAPACITY + 1).is_null());
    assert!(apex_engine_create(usize::MAX).is_null());

    // A failed request must not poison subsequent valid allocations.
    for capacity in [0, 1, 3, 128] {
        let engine = apex_engine_create(capacity);
        assert!(!engine.is_null(), "valid capacity {capacity} was rejected");
        unsafe { apex_engine_destroy(engine) };
    }
}
