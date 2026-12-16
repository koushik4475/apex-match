//! Reject malformed C ABI orders without changing either side of a live book.
use apex_match::ffi::{
    apex_engine_cancel_order, apex_engine_create, apex_engine_destroy, apex_engine_get_l2_snapshot,
    apex_engine_submit_order, ApexL2SnapshotC, ApexOrderC,
};
use std::mem::MaybeUninit;

#[test]
fn malformed_crossing_orders_preserve_two_sided_book_and_sequence() {
    let engine = apex_engine_create(16);
    assert!(!engine.is_null());
    let bid = ApexOrderC {
        order_id: 9101,
        trader_id: 1,
        symbol_id: 91,
        side: 0,
        order_type: 0,
        tif: 0,
        stp_mode: 0,
        price: 100,
        qty: 7,
        timestamp_ns: 1,
    };
    let ask = ApexOrderC {
        order_id: 9102,
        trader_id: 2,
        side: 1,
        price: 200,
        qty: 9,
        ..bid
    };
    let mut output = MaybeUninit::<ApexL2SnapshotC>::uninit();
    unsafe {
        assert_eq!(apex_engine_submit_order(engine, &bid), 0);
        assert_eq!(apex_engine_submit_order(engine, &ask), 0);
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, 91, output.as_mut_ptr()),
            0
        );
        let before = output.as_ptr().read();
        assert_eq!((before.bid_count, before.ask_count), (1, 1));

        for field in 0..4_u64 {
            let mut crossing = ApexOrderC {
                order_id: 9200 + field,
                trader_id: 3,
                price: 200,
                qty: 2,
                timestamp_ns: 3,
                ..bid
            };
            match field {
                0 => crossing.side = 2,
                1 => crossing.order_type = 5,
                2 => crossing.tif = 4,
                _ => crossing.stp_mode = 4,
            }
            assert_eq!(apex_engine_submit_order(engine, &crossing), -1);
            assert_eq!(
                apex_engine_get_l2_snapshot(engine, 91, output.as_mut_ptr()),
                0
            );
            let after = output.as_ptr().read();
            assert_eq!(after.sequence, before.sequence);
            assert_eq!((after.bid_count, after.ask_count), (1, 1));
            assert_eq!(
                (
                    after.bids[0].price,
                    after.bids[0].qty,
                    after.bids[0].order_count
                ),
                (100, 7, 1)
            );
            assert_eq!(
                (
                    after.asks[0].price,
                    after.asks[0].qty,
                    after.asks[0].order_count
                ),
                (200, 9, 1)
            );
        }
        assert_eq!(apex_engine_cancel_order(engine, 91, bid.order_id), 0);
        assert_eq!(apex_engine_cancel_order(engine, 91, ask.order_id), 0);
        apex_engine_destroy(engine);
    }
}
