//! Public C ABI allocation-boundary regression coverage.
//! Only live handles returned by the exported constructor are dereferenced.

use apex_match::ffi::{apex_engine_create, apex_engine_destroy, apex_engine_poll};

#[test]
fn oversized_capacity_is_rejected_without_affecting_existing_engine() {
    let survivor = apex_engine_create(16);
    assert!(!survivor.is_null());

    // Untrusted C size_t input must be rejected before next_power_of_two
    // arithmetic or an allocation proportional to the requested capacity.
    assert!(apex_engine_create(usize::MAX).is_null());
    assert!(apex_engine_create((1 << 20) + 1).is_null());

    unsafe {
        assert_eq!(apex_engine_poll(survivor, 0), 0);
        assert_eq!(apex_engine_poll(survivor, usize::MAX), 0);
        apex_engine_destroy(survivor);
    }
}

#[test]
fn rejected_capacity_never_produces_a_dereferenceable_handle() {
    let rejected = apex_engine_create(usize::MAX);
    assert!(rejected.is_null());
    unsafe {
        // Null is explicitly supported by the destructor and rejected by poll.
        assert_eq!(apex_engine_poll(rejected, usize::MAX), -1);
        apex_engine_destroy(rejected);
    }
}
