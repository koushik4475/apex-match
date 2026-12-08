//! Regression tests for the public C ABI poll count boundary.
//! These tests use only the exported API and caller-owned handles.

use apex_match::ffi::{apex_engine_create, apex_engine_destroy, apex_engine_poll};

#[test]
fn empty_engine_poll_accepts_extreme_c_size_t_limits() {
    let engine = apex_engine_create(16);
    assert!(!engine.is_null());
    unsafe {
        // A C caller may pass SIZE_MAX. The empty queue must not overflow
        // counters, attempt a proportional allocation, or return an error.
        assert_eq!(apex_engine_poll(engine, usize::MAX), 0);
        assert_eq!(apex_engine_poll(engine, 0), 0);
        assert_eq!(apex_engine_poll(engine, 1), 0);
        apex_engine_destroy(engine);
    }
}

#[test]
fn independent_engine_polling_does_not_consume_peer_events() {
    let first = apex_engine_create(16);
    let second = apex_engine_create(16);
    assert!(!first.is_null());
    assert!(!second.is_null());
    unsafe {
        assert_eq!(apex_engine_poll(first, usize::MAX), 0);
        assert_eq!(apex_engine_poll(second, usize::MAX), 0);
        apex_engine_destroy(first);
        // The surviving handle remains independently usable.
        assert_eq!(apex_engine_poll(second, usize::MAX), 0);
        apex_engine_destroy(second);
    }
}
