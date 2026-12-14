//! Regression: removing a complete price level must not leave stale L2 liquidity.
//! The C ABI engine handle remains uniquely owned throughout the test.
use apex_match::ffi::{
    apex_engine_cancel_order, apex_engine_create, apex_engine_destroy, apex_engine_get_l2_snapshot,
    apex_engine_submit_order, ApexL2SnapshotC, ApexOrderC,
};

#[test]
fn ffi_l2_removes_exhausted_price_levels_and_preserves_other_symbols() {
    let engine = apex_engine_create(32);
    assert!(!engine.is_null());

    unsafe {
        for (id, symbol, price) in [
            (1, 42, 10_000),
            (2, 42, 10_000),
            (3, 42, 9_900),
            (4, 43, 8_000),
        ] {
            let order = ApexOrderC {
                order_id: id,
                trader_id: 7,
                symbol_id: symbol,
                side: 0,
                order_type: 0,
                tif: 0,
                stp_mode: 0,
                price,
                qty: 2,
                timestamp_ns: id,
            };
            assert_eq!(apex_engine_submit_order(engine, &order), 0);
        }

        let mut output = std::mem::MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(apex_engine_cancel_order(engine, 42, 1), 0);
        assert_eq!(apex_engine_cancel_order(engine, 42, 2), 0);
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, 42, output.as_mut_ptr()),
            0
        );
        let snap = output.as_ptr().read();
        assert_eq!(snap.bid_count, 1);
        assert_eq!(snap.bids[0].price, 9_900);
        assert_eq!(snap.bids[0].qty, 2);
        assert_eq!(snap.bids[0].order_count, 1);

        assert_eq!(
            apex_engine_get_l2_snapshot(engine, 43, output.as_mut_ptr()),
            0
        );
        let other = output.as_ptr().read();
        assert_eq!(other.bid_count, 1);
        assert_eq!(other.bids[0].price, 8_000);
        assert_eq!(other.bids[0].qty, 2);
        assert_eq!(other.bids[0].order_count, 1);
        // Reading a snapshot must not mutate the book or its sequence.
        let mut repeated = std::mem::MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, 43, repeated.as_mut_ptr()),
            0
        );
        let second = repeated.assume_init();
        assert_eq!(second.symbol_id, other.symbol_id);
        assert_eq!(second.sequence, other.sequence);
        assert_eq!(second.timestamp_ns, other.timestamp_ns);
        assert_eq!(second.bid_count, other.bid_count);
        assert_eq!(second.ask_count, other.ask_count);
        assert_eq!(second.bids[0].price, other.bids[0].price);
        assert_eq!(second.bids[0].qty, other.bids[0].qty);
        assert_eq!(second.bids[0].order_count, other.bids[0].order_count);
        apex_engine_destroy(engine);
    }
}
