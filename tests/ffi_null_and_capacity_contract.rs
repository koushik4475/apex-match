//! Executable null-pointer and capacity contracts for the public C ABI.
//! Non-null forged/dangling pointers are caller UB and deliberately not tested.
use apex_match::ffi::{
    apex_engine_cancel_order, apex_engine_create, apex_engine_destroy, apex_engine_get_l2_snapshot,
    apex_engine_poll, apex_engine_submit_order, ApexL2SnapshotC, ApexOrderC,
};
use std::ffi::c_void;
use std::mem::MaybeUninit;
use std::ptr;

#[test]
fn null_handles_and_buffers_fail_without_dereference() {
    let null_engine = ptr::null_mut::<c_void>();
    let mut snapshot = MaybeUninit::<ApexL2SnapshotC>::uninit();
    let order = ApexOrderC {
        order_id: 1,
        trader_id: 1,
        symbol_id: 1,
        side: 0,
        order_type: 0,
        tif: 0,
        stp_mode: 0,
        price: 100,
        qty: 1,
        timestamp_ns: 1,
    };
    unsafe {
        apex_engine_destroy(null_engine);
        assert_eq!(apex_engine_submit_order(null_engine, &order), -1);
        assert_eq!(apex_engine_submit_order(null_engine, ptr::null()), -1);
        assert_eq!(apex_engine_cancel_order(null_engine, 1, 1), -1);
        assert_eq!(apex_engine_poll(null_engine, 1), -1);
        assert_eq!(
            apex_engine_get_l2_snapshot(null_engine, 1, snapshot.as_mut_ptr()),
            -1
        );

        let engine = apex_engine_create(16);
        assert!(!engine.is_null());
        assert_eq!(apex_engine_submit_order(engine, ptr::null()), -1);
        assert_eq!(apex_engine_get_l2_snapshot(engine, 1, ptr::null_mut()), -1);
        // A failed call must not invalidate the still-live handle.
        assert_eq!(apex_engine_submit_order(engine, &order), 0);
        assert_eq!(apex_engine_cancel_order(engine, 1, 1), 0);
        apex_engine_destroy(engine);
    }
}

#[test]
fn oversized_ring_capacity_is_rejected_before_allocation() {
    assert!(apex_engine_create((1 << 20) + 1).is_null());
    assert!(apex_engine_create(usize::MAX).is_null());
}

#[test]
fn zero_and_non_power_of_two_capacities_create_usable_handles() {
    // Zero selects the documented default; odd capacities exercise rounding.
    for capacity in [0, 3, 17] {
        let engine = apex_engine_create(capacity);
        assert!(!engine.is_null(), "capacity {capacity} should be accepted");
        unsafe {
            assert_eq!(apex_engine_poll(engine, 0), 0);
            apex_engine_destroy(engine);
        }
    }
}

#[test]
fn invalid_order_discriminants_are_rejected_without_poisoning_handle() {
    let engine = apex_engine_create(16);
    assert!(!engine.is_null());
    let valid = ApexOrderC {
        order_id: 42,
        trader_id: 7,
        symbol_id: 1,
        side: 0,
        order_type: 0,
        tif: 0,
        stp_mode: 0,
        price: 100,
        qty: 1,
        timestamp_ns: 1,
    };
    unsafe {
        for invalid_field in 0..4 {
            let mut order = ApexOrderC { ..valid };
            match invalid_field {
                0 => order.side = u8::MAX,
                1 => order.order_type = u8::MAX,
                2 => order.tif = u8::MAX,
                _ => order.stp_mode = u8::MAX,
            }
            assert_eq!(apex_engine_submit_order(engine, &order), -1);
        }
        // Invalid enum bytes must not mutate the book or invalidate the handle.
        assert_eq!(apex_engine_submit_order(engine, &valid), 0);
        assert_eq!(
            apex_engine_cancel_order(engine, valid.symbol_id, valid.order_id),
            0
        );
        apex_engine_destroy(engine);
    }
}
