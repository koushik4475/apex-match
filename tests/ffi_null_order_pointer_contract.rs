//! Null order pointers must not mutate an otherwise live matching engine.
use apex_match::ffi::{
    apex_engine_create, apex_engine_destroy, apex_engine_get_l2_snapshot,
    apex_engine_submit_order, ApexL2SnapshotC, ApexOrderC,
};
use std::mem::MaybeUninit;
use std::ptr;

#[test]
fn null_order_pointer_rejected_without_mutating_live_book() {
    let engine = apex_engine_create(3);
    assert!(!engine.is_null());
    let order = ApexOrderC {
        order_id: 1001,
        trader_id: 9,
        symbol_id: 73,
        side: 0,
        order_type: 0,
        tif: 0,
        stp_mode: 0,
        price: 125,
        qty: 6,
        timestamp_ns: 1001,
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
            apex_engine_submit_order(ptr::null_mut(), ptr::null()),
            -1
        );
        assert_eq!(
            apex_engine_submit_order(ptr::null_mut(), &order),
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
        assert_eq!(after.bids[0].price, order.price);
        assert_eq!(after.bids[0].qty, order.qty);
        assert_eq!(after.bids[0].order_count, before.bids[0].order_count);
        apex_engine_destroy(engine);
    }
}
