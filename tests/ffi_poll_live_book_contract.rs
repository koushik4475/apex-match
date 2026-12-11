//! Regression: extreme C size_t polling must preserve a live resting book.
//! A successful empty poll is not an order-book mutation.

use apex_match::ffi::{
    apex_engine_cancel_order, apex_engine_create, apex_engine_destroy, apex_engine_get_l2_snapshot,
    apex_engine_poll, apex_engine_submit_order, ApexL2SnapshotC, ApexOrderC,
};
use std::mem::MaybeUninit;

#[test]
fn extreme_poll_limits_preserve_live_book_and_sequence() {
    let engine = apex_engine_create(16);
    assert!(!engine.is_null());
    let order = ApexOrderC {
        order_id: 101,
        trader_id: 7,
        symbol_id: 23,
        side: 0,
        order_type: 0,
        tif: 0,
        stp_mode: 0,
        price: 10_000,
        qty: 4,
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
        assert_eq!(before.bid_count, 1);
        assert_eq!(before.bids[0].qty, order.qty);

        for limit in [0, 1, usize::MAX, 0] {
            assert_eq!(apex_engine_poll(engine, limit), 0);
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
        }

        assert_eq!(
            apex_engine_cancel_order(engine, order.symbol_id, order.order_id),
            0
        );
        apex_engine_destroy(engine);
    }
}
