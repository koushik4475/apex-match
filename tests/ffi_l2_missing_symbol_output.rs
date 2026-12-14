//! A failed L2 lookup must not publish a partial snapshot into caller storage.
use apex_match::ffi::{
    apex_engine_create, apex_engine_destroy, apex_engine_get_l2_snapshot, apex_engine_submit_order,
    ApexL2SnapshotC, ApexOrderC,
};

#[test]
fn missing_symbol_preserves_caller_snapshot_until_success() {
    let engine = apex_engine_create(16);
    assert!(!engine.is_null());
    // All fields of this C struct are integer types, so zero is valid.
    let mut output: ApexL2SnapshotC = unsafe { std::mem::zeroed() };
    output.symbol_id = 999;
    output.sequence = 123;
    output.timestamp_ns = 456;
    output.bid_count = 7;
    output.bids[0].price = 888;
    unsafe {
        assert_eq!(apex_engine_get_l2_snapshot(engine, 42, &mut output), -2);
        assert_eq!(output.symbol_id, 999);
        assert_eq!(output.sequence, 123);
        assert_eq!(output.timestamp_ns, 456);
        assert_eq!(output.bid_count, 7);
        assert_eq!(output.bids[0].price, 888);

        let order = ApexOrderC {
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
        assert_eq!(apex_engine_submit_order(engine, &order), 0);
        assert_eq!(apex_engine_get_l2_snapshot(engine, 42, &mut output), 0);
        assert_eq!(output.symbol_id, 42);
        assert_eq!(output.bid_count, 1);
        assert_eq!(output.bids[0].price, order.price);
        assert_eq!(output.bids[0].qty, order.qty);
        // A later failed lookup must not clobber a previously valid snapshot.
        let sequence = output.sequence;
        let timestamp_ns = output.timestamp_ns;
        assert_eq!(apex_engine_get_l2_snapshot(engine, 43, &mut output), -2);
        assert_eq!(output.symbol_id, 42);
        assert_eq!(output.sequence, sequence);
        assert_eq!(output.timestamp_ns, timestamp_ns);
        assert_eq!(output.bid_count, 1);
        assert_eq!(output.bids[0].price, order.price);
        assert_eq!(output.bids[0].qty, order.qty);
        apex_engine_destroy(engine);
    }
}
