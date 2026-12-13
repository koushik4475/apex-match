//! Public C ABI L2 aggregation and cancellation regression.
//! Only a uniquely owned live engine handle is used.
use apex_match::ffi::{
    apex_engine_cancel_order, apex_engine_create, apex_engine_destroy, apex_engine_get_l2_snapshot,
    apex_engine_submit_order, ApexL2SnapshotC, ApexOrderC,
};

#[test]
fn ffi_l2_aggregates_same_price_and_updates_after_partial_level_cancel() {
    let engine = apex_engine_create(32);
    assert!(!engine.is_null());
    unsafe {
        for (id, side, price, qty) in [
            (1, 0, 10_000, 3),
            (2, 0, 10_000, 5),
            (3, 0, 9_900, 7),
            (4, 1, 10_200, 11),
            (5, 1, 10_200, 13),
        ] {
            let order = ApexOrderC {
                order_id: id,
                trader_id: 7,
                symbol_id: 42,
                side,
                order_type: 0,
                tif: 0,
                stp_mode: 0,
                price,
                qty,
                timestamp_ns: id,
            };
            assert_eq!(apex_engine_submit_order(engine, &order), 0);
        }

        let mut output = std::mem::MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, 42, output.as_mut_ptr()),
            0
        );
        let first = output.as_ptr().read();
        assert_eq!((first.bid_count, first.ask_count), (2, 1));
        assert_eq!(
            (
                first.bids[0].price,
                first.bids[0].qty,
                first.bids[0].order_count
            ),
            (10_000, 8, 2)
        );
        assert_eq!(
            (
                first.bids[1].price,
                first.bids[1].qty,
                first.bids[1].order_count
            ),
            (9_900, 7, 1)
        );
        assert_eq!(
            (
                first.asks[0].price,
                first.asks[0].qty,
                first.asks[0].order_count
            ),
            (10_200, 24, 2)
        );

        assert_eq!(apex_engine_cancel_order(engine, 42, 2), 0);
        assert_eq!(apex_engine_cancel_order(engine, 42, 4), 0);
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, 42, output.as_mut_ptr()),
            0
        );
        let second = output.as_ptr().read();
        assert_eq!((second.bid_count, second.ask_count), (2, 1));
        assert_eq!(
            (
                second.bids[0].price,
                second.bids[0].qty,
                second.bids[0].order_count
            ),
            (10_000, 3, 1)
        );
        assert_eq!(
            (
                second.asks[0].price,
                second.asks[0].qty,
                second.asks[0].order_count
            ),
            (10_200, 13, 1)
        );
        apex_engine_destroy(engine);
    }
}
