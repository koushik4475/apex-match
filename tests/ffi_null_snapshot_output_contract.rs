//! A null snapshot destination must not change a live book or poison later reads.
use apex_match::ffi::{
    apex_engine_create, apex_engine_destroy, apex_engine_get_l2_snapshot, apex_engine_submit_order,
    ApexL2SnapshotC, ApexOrderC,
};
use std::mem::MaybeUninit;
use std::ptr;

#[test]
fn null_snapshot_output_preserves_live_book_and_allows_subsequent_read() {
    let engine = apex_engine_create(16);
    assert!(!engine.is_null());
    let order = ApexOrderC {
        order_id: 2101,
        trader_id: 21,
        symbol_id: 91,
        side: 0,
        order_type: 0,
        tif: 0,
        stp_mode: 0,
        price: 150,
        qty: 8,
        timestamp_ns: 2101,
    };
    unsafe {
        assert_eq!(apex_engine_submit_order(engine, &order), 0);
        let mut before = MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, order.symbol_id, before.as_mut_ptr()),
            0
        );
        let before = before.assume_init();

        assert_eq!(
            apex_engine_get_l2_snapshot(engine, order.symbol_id, ptr::null_mut()),
            -1
        );
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, u32::MAX, ptr::null_mut()),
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
