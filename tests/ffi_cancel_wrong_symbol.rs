//! A rejected cancellation for another symbol must not remove a live order.
use apex_match::ffi::{
    apex_engine_cancel_order, apex_engine_create, apex_engine_destroy, apex_engine_get_l2_snapshot,
    apex_engine_submit_order, ApexL2SnapshotC, ApexOrderC,
};
use std::mem::MaybeUninit;

#[test]
fn wrong_symbol_cancel_preserves_live_order_and_allows_correct_cancel() {
    let engine = apex_engine_create(16);
    assert!(!engine.is_null());
    let order = ApexOrderC {
        order_id: 100,
        trader_id: 7,
        symbol_id: 42,
        side: 0,
        order_type: 0,
        tif: 0,
        stp_mode: 0,
        price: 10_000,
        qty: 3,
        timestamp_ns: 1,
    };
    let mut snapshot = MaybeUninit::<ApexL2SnapshotC>::uninit();
    unsafe {
        assert_eq!(apex_engine_submit_order(engine, &order), 0);
        assert_eq!(apex_engine_cancel_order(engine, 43, order.order_id), -2);
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, 42, snapshot.as_mut_ptr()),
            0
        );
        let before = snapshot.as_ptr().read();
        assert_eq!(before.bid_count, 1);
        assert_eq!(before.bids[0].price, order.price);
        assert_eq!(before.bids[0].qty, order.qty);

        assert_eq!(apex_engine_cancel_order(engine, 42, order.order_id), 0);
        assert_eq!(apex_engine_cancel_order(engine, 42, order.order_id), -2);
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, 42, snapshot.as_mut_ptr()),
            0
        );
        let after = snapshot.as_ptr().read();
        assert_eq!(after.bid_count, 0);
        assert_eq!(after.ask_count, 0);
        apex_engine_destroy(engine);
    }
}

#[test]
fn wrong_symbol_cancel_preserves_ask_liquidity() {
    let engine = apex_engine_create(16);
    assert!(!engine.is_null());
    let order = ApexOrderC {
        order_id: 101,
        trader_id: 8,
        symbol_id: 52,
        side: 1,
        order_type: 0,
        tif: 0,
        stp_mode: 0,
        price: 12_000,
        qty: 5,
        timestamp_ns: 2,
    };
    let mut snapshot = MaybeUninit::<ApexL2SnapshotC>::uninit();
    unsafe {
        assert_eq!(apex_engine_submit_order(engine, &order), 0);
        assert_eq!(apex_engine_cancel_order(engine, 53, order.order_id), -2);
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, 52, snapshot.as_mut_ptr()),
            0
        );
        let before = snapshot.as_ptr().read();
        assert_eq!(before.ask_count, 1);
        assert_eq!(before.asks[0].price, order.price);
        assert_eq!(before.asks[0].qty, order.qty);
        assert_eq!(before.bid_count, 0);

        assert_eq!(apex_engine_cancel_order(engine, 52, order.order_id), 0);
        assert_eq!(apex_engine_cancel_order(engine, 52, order.order_id), -2);
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, 52, snapshot.as_mut_ptr()),
            0
        );
        let after = snapshot.as_ptr().read();
        assert_eq!(after.ask_count, 0);
        assert_eq!(after.bid_count, 0);
        apex_engine_destroy(engine);
    }
}
