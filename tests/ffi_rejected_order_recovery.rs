//! Rejected malformed C orders must not poison a fresh engine or create liquidity.
use apex_match::ffi::{
    apex_engine_create, apex_engine_destroy, apex_engine_get_l2_snapshot, apex_engine_submit_order,
    ApexL2SnapshotC, ApexOrderC,
};

#[test]
fn malformed_order_on_empty_engine_does_not_prevent_valid_submission() {
    let engine = apex_engine_create(16);
    assert!(!engine.is_null());
    let mut order = ApexOrderC {
        order_id: 1,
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
    unsafe {
        // Reject malformed input before any symbol book is created.
        order.side = u8::MAX;
        assert_eq!(apex_engine_submit_order(engine, &order), -1);
        let mut snapshot = std::mem::MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, 42, snapshot.as_mut_ptr()),
            -2
        );

        // The same caller-owned order can be repaired and submitted normally.
        order.side = 0;
        assert_eq!(apex_engine_submit_order(engine, &order), 0);
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, 42, snapshot.as_mut_ptr()),
            0
        );
        let snapshot = snapshot.assume_init();
        assert_eq!(snapshot.symbol_id, 42);
        assert_eq!(snapshot.bid_count, 1);
        assert_eq!(snapshot.ask_count, 0);
        assert_eq!(snapshot.bids[0].price, order.price);
        assert_eq!(snapshot.bids[0].qty, order.qty);
        assert_eq!(snapshot.bids[0].order_count, 1);
        apex_engine_destroy(engine);
    }
}
