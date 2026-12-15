//! Separate C ABI engine handles must not share order-book state.
use apex_match::ffi::{
    apex_engine_cancel_order, apex_engine_create, apex_engine_destroy, apex_engine_get_l2_snapshot,
    apex_engine_submit_order, ApexL2SnapshotC, ApexOrderC,
};
use std::mem::MaybeUninit;

#[test]
fn independent_engines_isolate_identical_symbol_and_order_ids() {
    let first = apex_engine_create(16);
    let second = apex_engine_create(16);
    assert!(!first.is_null());
    assert!(!second.is_null());
    assert_ne!(first, second);

    let order = ApexOrderC {
        order_id: 700,
        trader_id: 9,
        symbol_id: 81,
        side: 0,
        order_type: 0,
        tif: 0,
        stp_mode: 0,
        price: 10_000,
        qty: 4,
        timestamp_ns: 1,
    };
    let other = ApexOrderC { qty: 7, ..order };
    let mut snapshot = MaybeUninit::<ApexL2SnapshotC>::uninit();
    unsafe {
        assert_eq!(apex_engine_submit_order(first, &order), 0);
        assert_eq!(apex_engine_submit_order(second, &other), 0);
        assert_eq!(
            apex_engine_cancel_order(first, order.symbol_id, order.order_id),
            0
        );

        assert_eq!(
            apex_engine_get_l2_snapshot(second, order.symbol_id, snapshot.as_mut_ptr()),
            0
        );
        let still_live = snapshot.as_ptr().read();
        assert_eq!(still_live.bid_count, 1);
        assert_eq!(still_live.ask_count, 0);
        assert_eq!(still_live.bids[0].price, other.price);
        assert_eq!(still_live.bids[0].qty, other.qty);
        assert_eq!(still_live.bids[0].order_count, 1);

        // Cancellation must remove liquidity only from the targeted handle.
        assert_eq!(
            apex_engine_get_l2_snapshot(first, order.symbol_id, snapshot.as_mut_ptr()),
            0
        );
        let cancelled_first = snapshot.as_ptr().read();
        assert_eq!(cancelled_first.bid_count, 0);
        assert_eq!(cancelled_first.ask_count, 0);

        apex_engine_destroy(first);
        assert_eq!(
            apex_engine_get_l2_snapshot(second, order.symbol_id, snapshot.as_mut_ptr()),
            0
        );
        let after_destroy = snapshot.as_ptr().read();
        assert_eq!(after_destroy.bid_count, 1);
        assert_eq!(after_destroy.bids[0].qty, other.qty);
        assert_eq!(
            apex_engine_cancel_order(second, other.symbol_id, other.order_id),
            0
        );
        assert_eq!(
            apex_engine_get_l2_snapshot(second, other.symbol_id, snapshot.as_mut_ptr()),
            0
        );
        let cancelled_second = snapshot.as_ptr().read();
        assert_eq!(cancelled_second.bid_count, 0);
        assert_eq!(cancelled_second.ask_count, 0);
        apex_engine_destroy(second);
    }
}
