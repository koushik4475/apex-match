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
        for (invalid_field, invalid_value) in [
            (0, 2),
            (1, 5),
            (2, 4),
            (3, 4),
            (0, 255),
            (1, 255),
            (2, 255),
            (3, 255),
        ] {
            let mut order = ApexOrderC { ..valid };
            match invalid_field {
                0 => order.side = invalid_value,
                1 => order.order_type = invalid_value,
                2 => order.tif = invalid_value,
                _ => order.stp_mode = invalid_value,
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

#[test]
fn malformed_orders_preserve_existing_l2_book() {
    let engine = apex_engine_create(16);
    assert!(!engine.is_null());
    let resting = ApexOrderC {
        order_id: 81,
        trader_id: 4,
        symbol_id: 2,
        side: 0,
        order_type: 0,
        tif: 0,
        stp_mode: 0,
        price: 250,
        qty: 9,
        timestamp_ns: 1,
    };
    unsafe {
        assert_eq!(apex_engine_submit_order(engine, &resting), 0);
        // Keep both sides populated to detect accidental mutation of either side.
        let ask = ApexOrderC {
            order_id: 82,
            trader_id: 6,
            side: 1,
            price: 300,
            ..resting
        };
        assert_eq!(apex_engine_submit_order(engine, &ask), 0);
        let mut before = MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, 2, before.as_mut_ptr()),
            0
        );
        let before = before.assume_init();

        // Exercise both the first out-of-range byte and the maximum byte
        // against an already-populated book, not just an empty engine.
        for field in 0..8 {
            let mut invalid = ApexOrderC {
                order_id: 100 + field,
                trader_id: 5,
                symbol_id: 2,
                side: 1,
                order_type: 0,
                tif: 0,
                stp_mode: 0,
                price: 250,
                qty: 9,
                timestamp_ns: 2,
            };
            let value = if field < 4 {
                [2, 5, 4, 4][field as usize]
            } else {
                u8::MAX
            };
            match field % 4 {
                0 => invalid.side = value,
                1 => invalid.order_type = value,
                2 => invalid.tif = value,
                _ => invalid.stp_mode = value,
            }
            assert_eq!(apex_engine_submit_order(engine, &invalid), -1);
        }

        let mut after = MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, 2, after.as_mut_ptr()),
            0
        );
        let after = after.assume_init();
        assert_eq!(after.sequence, before.sequence);
        assert_eq!(after.bid_count, before.bid_count);
        assert_eq!(after.ask_count, before.ask_count);
        assert_eq!(after.bids[0].price, before.bids[0].price);
        assert_eq!(after.bids[0].qty, before.bids[0].qty);
        assert_eq!(after.bids[0].order_count, before.bids[0].order_count);
        assert_eq!(after.asks[0].price, before.asks[0].price);
        assert_eq!(after.asks[0].qty, before.asks[0].qty);
        assert_eq!(after.asks[0].order_count, before.asks[0].order_count);
        assert_eq!(apex_engine_cancel_order(engine, 2, resting.order_id), 0);
        assert_eq!(apex_engine_cancel_order(engine, 2, ask.order_id), 0);
        apex_engine_destroy(engine);
    }
}

#[test]
fn null_order_and_snapshot_output_preserve_populated_book() {
    let engine = apex_engine_create(16);
    assert!(!engine.is_null());
    let order = ApexOrderC {
        order_id: 901,
        trader_id: 17,
        symbol_id: 4,
        side: 0,
        order_type: 0,
        tif: 0,
        stp_mode: 0,
        price: 123,
        qty: 5,
        timestamp_ns: 1,
    };
    unsafe {
        assert_eq!(apex_engine_submit_order(engine, &order), 0);
        let mut before = MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, order.symbol_id, before.as_mut_ptr()),
            0
        );
        let before = before.assume_init();

        assert_eq!(apex_engine_submit_order(engine, ptr::null()), -1);
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, order.symbol_id, ptr::null_mut()),
            -1
        );

        let mut after = MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, order.symbol_id, after.as_mut_ptr()),
            0
        );
        let after = after.assume_init();
        assert_eq!(after.sequence, before.sequence);
        assert_eq!(after.bid_count, before.bid_count);
        assert_eq!(after.ask_count, before.ask_count);
        assert_eq!(after.bids[0].price, before.bids[0].price);
        assert_eq!(after.bids[0].qty, before.bids[0].qty);
        assert_eq!(after.bids[0].order_count, before.bids[0].order_count);
        assert_eq!(
            apex_engine_cancel_order(engine, order.symbol_id, order.order_id),
            0
        );
        apex_engine_destroy(engine);
    }
}

#[test]
fn malformed_order_for_other_symbol_preserves_resting_book() {
    let engine = apex_engine_create(16);
    assert!(!engine.is_null());
    let resting = ApexOrderC {
        order_id: 1201,
        trader_id: 21,
        symbol_id: 7,
        side: 0,
        order_type: 0,
        tif: 0,
        stp_mode: 0,
        price: 500,
        qty: 3,
        timestamp_ns: 1,
    };
    unsafe {
        assert_eq!(apex_engine_submit_order(engine, &resting), 0);
        let mut before = MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, resting.symbol_id, before.as_mut_ptr()),
            0
        );
        let before = before.assume_init();

        // Reject an invalid discriminator on a different symbol without
        // altering an unrelated, already-populated book.
        let invalid = ApexOrderC {
            order_id: 1202,
            symbol_id: 8,
            side: u8::MAX,
            ..resting
        };
        assert_eq!(apex_engine_submit_order(engine, &invalid), -1);

        let mut after = MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, resting.symbol_id, after.as_mut_ptr()),
            0
        );
        let after = after.assume_init();
        assert_eq!(after.sequence, before.sequence);
        assert_eq!(after.bid_count, before.bid_count);
        assert_eq!(after.ask_count, before.ask_count);
        assert_eq!(after.bids[0].price, before.bids[0].price);
        assert_eq!(after.bids[0].qty, before.bids[0].qty);
        assert_eq!(after.bids[0].order_count, before.bids[0].order_count);
        assert_eq!(
            apex_engine_cancel_order(engine, resting.symbol_id, resting.order_id),
            0
        );
        apex_engine_destroy(engine);
    }
}

#[test]
fn missing_symbol_snapshot_does_not_change_existing_book() {
    let engine = apex_engine_create(16);
    assert!(!engine.is_null());
    let order = ApexOrderC {
        order_id: 1301,
        trader_id: 23,
        symbol_id: 9,
        side: 0,
        order_type: 0,
        tif: 0,
        stp_mode: 0,
        price: 700,
        qty: 4,
        timestamp_ns: 1,
    };
    unsafe {
        assert_eq!(apex_engine_submit_order(engine, &order), 0);
        let mut before = MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, 9, before.as_mut_ptr()),
            0
        );
        let before = before.assume_init();

        // A lookup for an absent symbol must not mutate an existing book.
        let mut missing = MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, 10, missing.as_mut_ptr()),
            -2
        );

        let mut after = MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, 9, after.as_mut_ptr()),
            0
        );
        let after = after.assume_init();
        assert_eq!(after.sequence, before.sequence);
        assert_eq!(after.bid_count, before.bid_count);
        assert_eq!(after.ask_count, before.ask_count);
        assert_eq!(after.bids[0].price, before.bids[0].price);
        assert_eq!(after.bids[0].qty, before.bids[0].qty);
        assert_eq!(after.bids[0].order_count, before.bids[0].order_count);
        assert_eq!(apex_engine_cancel_order(engine, 9, order.order_id), 0);
        apex_engine_destroy(engine);
    }
}

#[test]
fn cancelling_unknown_order_preserves_resting_l2_book() {
    let engine = apex_engine_create(16);
    assert!(!engine.is_null());
    let order = ApexOrderC {
        order_id: 1401,
        trader_id: 24,
        symbol_id: 11,
        side: 0,
        order_type: 0,
        tif: 0,
        stp_mode: 0,
        price: 800,
        qty: 6,
        timestamp_ns: 1,
    };
    unsafe {
        assert_eq!(apex_engine_submit_order(engine, &order), 0);
        let mut before = MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, order.symbol_id, before.as_mut_ptr()),
            0
        );
        let before = before.assume_init();

        assert_eq!(apex_engine_cancel_order(engine, order.symbol_id, 1402), -2);

        let mut after = MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, order.symbol_id, after.as_mut_ptr()),
            0
        );
        let after = after.assume_init();
        assert_eq!(after.sequence, before.sequence);
        assert_eq!(after.bid_count, before.bid_count);
        assert_eq!(after.ask_count, before.ask_count);
        assert_eq!(after.bids[0].price, before.bids[0].price);
        assert_eq!(after.bids[0].qty, before.bids[0].qty);
        assert_eq!(after.bids[0].order_count, before.bids[0].order_count);
        assert_eq!(
            apex_engine_cancel_order(engine, order.symbol_id, order.order_id),
            0
        );
        apex_engine_destroy(engine);
    }
}

#[test]
fn repeated_cancel_does_not_advance_surviving_book_sequence() {
    let engine = apex_engine_create(16);
    assert!(!engine.is_null());
    let first = ApexOrderC {
        order_id: 1501,
        trader_id: 31,
        symbol_id: 12,
        side: 0,
        order_type: 0,
        tif: 0,
        stp_mode: 0,
        price: 900,
        qty: 2,
        timestamp_ns: 1,
    };
    let surviving = ApexOrderC {
        order_id: 1502,
        trader_id: 32,
        price: 899,
        ..first
    };
    unsafe {
        assert_eq!(apex_engine_submit_order(engine, &first), 0);
        assert_eq!(apex_engine_submit_order(engine, &surviving), 0);
        assert_eq!(apex_engine_cancel_order(engine, 12, first.order_id), 0);
        let mut before = MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, 12, before.as_mut_ptr()),
            0
        );
        let before = before.assume_init();
        assert_eq!(before.bid_count, 1);
        assert_eq!(before.bids[0].price, surviving.price);
        assert_eq!(before.bids[0].qty, surviving.qty);

        // The first cancellation succeeded; repeating it must be a pure rejection.
        assert_eq!(apex_engine_cancel_order(engine, 12, first.order_id), -2);
        let mut after = MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, 12, after.as_mut_ptr()),
            0
        );
        let after = after.assume_init();
        assert_eq!(after.sequence, before.sequence);
        assert_eq!(after.bid_count, before.bid_count);
        assert_eq!(after.bids[0].price, before.bids[0].price);
        assert_eq!(after.bids[0].qty, before.bids[0].qty);
        assert_eq!(after.bids[0].order_count, before.bids[0].order_count);
        assert_eq!(apex_engine_cancel_order(engine, 12, surviving.order_id), 0);
        apex_engine_destroy(engine);
    }
}
