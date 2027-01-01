//! Cross-symbol regression for rejected C ABI order submissions.
//! Invalid orders on one symbol must not mutate another symbol's L2 snapshot.
use apex_match::ffi::{
    apex_engine_cancel_order, apex_engine_create, apex_engine_destroy, apex_engine_get_l2_snapshot,
    apex_engine_submit_order, ApexL2SnapshotC, ApexOrderC,
};
use std::mem::MaybeUninit;

unsafe fn snapshot(engine: *mut std::ffi::c_void, symbol: u32) -> ApexL2SnapshotC {
    let mut out = MaybeUninit::<ApexL2SnapshotC>::uninit();
    assert_eq!(
        apex_engine_get_l2_snapshot(engine, symbol, out.as_mut_ptr()),
        0
    );
    out.assume_init()
}

#[test]
fn invalid_order_on_one_symbol_preserves_both_books() {
    let engine = apex_engine_create(16);
    assert!(!engine.is_null());
    let first = ApexOrderC {
        order_id: 17101,
        trader_id: 71,
        symbol_id: 31,
        side: 0,
        order_type: 0,
        tif: 0,
        stp_mode: 0,
        price: 1000,
        qty: 5,
        timestamp_ns: 1,
    };
    let second = ApexOrderC {
        order_id: 17102,
        symbol_id: 32,
        price: 2000,
        qty: 9,
        ..first
    };
    unsafe {
        assert_eq!(apex_engine_submit_order(engine, &first), 0);
        assert_eq!(apex_engine_submit_order(engine, &second), 0);
        let before_a = snapshot(engine, first.symbol_id);
        let before_b = snapshot(engine, second.symbol_id);
        let invalid = ApexOrderC {
            order_id: 17103,
            price: 0,
            ..second
        };
        assert_ne!(apex_engine_submit_order(engine, &invalid), 0);
        let after_a = snapshot(engine, first.symbol_id);
        let after_b = snapshot(engine, second.symbol_id);
        for (before, after) in [(before_a, after_a), (before_b, after_b)] {
            assert_eq!(after.sequence, before.sequence);
            assert_eq!(after.bid_count, before.bid_count);
            assert_eq!(after.ask_count, before.ask_count);
            assert_eq!(after.bids[0].price, before.bids[0].price);
            assert_eq!(after.bids[0].qty, before.bids[0].qty);
            assert_eq!(after.bids[0].order_count, before.bids[0].order_count);
        }
        assert_eq!(
            apex_engine_cancel_order(engine, first.symbol_id, first.order_id),
            0
        );
        assert_eq!(
            apex_engine_cancel_order(engine, second.symbol_id, second.order_id),
            0
        );
        apex_engine_destroy(engine);
    }
}

#[test]
fn zero_quantity_on_one_symbol_preserves_both_books() {
    let engine = apex_engine_create(16);
    assert!(!engine.is_null());
    let first = ApexOrderC {
        order_id: 17201,
        trader_id: 71,
        symbol_id: 31,
        side: 0,
        order_type: 0,
        tif: 0,
        stp_mode: 0,
        price: 1000,
        qty: 5,
        timestamp_ns: 1,
    };
    let second = ApexOrderC {
        order_id: 17202,
        symbol_id: 32,
        price: 2000,
        qty: 9,
        ..first
    };
    unsafe {
        assert_eq!(apex_engine_submit_order(engine, &first), 0);
        assert_eq!(apex_engine_submit_order(engine, &second), 0);
        let before_a = snapshot(engine, first.symbol_id);
        let before_b = snapshot(engine, second.symbol_id);
        let invalid = ApexOrderC {
            order_id: 17203,
            qty: 0,
            ..second
        };
        assert_ne!(apex_engine_submit_order(engine, &invalid), 0);
        let after_a = snapshot(engine, first.symbol_id);
        let after_b = snapshot(engine, second.symbol_id);
        for (before, after) in [(before_a, after_a), (before_b, after_b)] {
            assert_eq!(after.sequence, before.sequence);
            assert_eq!(after.bid_count, before.bid_count);
            assert_eq!(after.ask_count, before.ask_count);
            assert_eq!(after.bids[0].price, before.bids[0].price);
            assert_eq!(after.bids[0].qty, before.bids[0].qty);
            assert_eq!(after.bids[0].order_count, before.bids[0].order_count);
        }
        assert_eq!(
            apex_engine_cancel_order(engine, first.symbol_id, first.order_id),
            0
        );
        assert_eq!(
            apex_engine_cancel_order(engine, second.symbol_id, second.order_id),
            0
        );
        apex_engine_destroy(engine);
    }
}

#[test]
fn duplicate_id_on_one_symbol_preserves_both_books() {
    let engine = apex_engine_create(16);
    assert!(!engine.is_null());
    let first = ApexOrderC {
        order_id: 17301,
        trader_id: 71,
        symbol_id: 31,
        side: 0,
        order_type: 0,
        tif: 0,
        stp_mode: 0,
        price: 1000,
        qty: 5,
        timestamp_ns: 1,
    };
    let second = ApexOrderC {
        order_id: 17302,
        symbol_id: 32,
        price: 2000,
        qty: 9,
        ..first
    };
    unsafe {
        assert_eq!(apex_engine_submit_order(engine, &first), 0);
        assert_eq!(apex_engine_submit_order(engine, &second), 0);
        let before_a = snapshot(engine, first.symbol_id);
        let before_b = snapshot(engine, second.symbol_id);
        let duplicate = ApexOrderC {
            price: 2100,
            qty: 7,
            ..second
        };
        assert_ne!(apex_engine_submit_order(engine, &duplicate), 0);
        let after_a = snapshot(engine, first.symbol_id);
        let after_b = snapshot(engine, second.symbol_id);
        for (before, after) in [(before_a, after_a), (before_b, after_b)] {
            assert_eq!(after.sequence, before.sequence);
            assert_eq!(after.bid_count, before.bid_count);
            assert_eq!(after.ask_count, before.ask_count);
            assert_eq!(after.bids[0].price, before.bids[0].price);
            assert_eq!(after.bids[0].qty, before.bids[0].qty);
            assert_eq!(after.bids[0].order_count, before.bids[0].order_count);
        }
        assert_eq!(
            apex_engine_cancel_order(engine, first.symbol_id, first.order_id),
            0
        );
        assert_eq!(
            apex_engine_cancel_order(engine, second.symbol_id, second.order_id),
            0
        );
        apex_engine_destroy(engine);
    }
}
