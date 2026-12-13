//! Null C ABI arguments must return documented errors without dereferencing them.
use apex_match::ffi::{
    apex_engine_cancel_order, apex_engine_create, apex_engine_destroy, apex_engine_get_l2_snapshot,
    apex_engine_poll, apex_engine_submit_order,
};
use std::ptr;

#[test]
fn ffi_null_arguments_are_rejected_and_live_engine_recovers() {
    let null_engine = ptr::null_mut();
    let null_order = ptr::null();
    let null_snapshot = ptr::null_mut();

    unsafe {
        // Null destroy is explicitly supported and must be a no-op.
        apex_engine_destroy(null_engine);
        assert_eq!(apex_engine_submit_order(null_engine, null_order), -1);
        assert_eq!(apex_engine_cancel_order(null_engine, 1, 1), -1);
        assert_eq!(apex_engine_poll(null_engine, 1), -1);
        assert_eq!(
            apex_engine_get_l2_snapshot(null_engine, 1, null_snapshot),
            -1
        );
    }

    let engine = apex_engine_create(128);
    assert!(!engine.is_null());
    unsafe {
        assert_eq!(apex_engine_submit_order(engine, null_order), -1);
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, 1, null_snapshot),
            -1
        );
        // A rejected request must not invalidate the live handle.
        assert_eq!(apex_engine_poll(engine, 0), 0);
        apex_engine_destroy(engine);
    }
}
