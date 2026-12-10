//! Invalid snapshot output pointers must not mutate a live book.
use apex_match::ffi::{
    apex_engine_create, apex_engine_destroy, apex_engine_get_l2_snapshot, apex_engine_submit_order,
    ApexL2SnapshotC, ApexOrderC,
};
use std::mem::MaybeUninit;
use std::ptr;

#[test]
fn null_snapshot_output_does_not_mutate_book_or_block_next_read() {
    let engine = apex_engine_create(16);
    assert!(!engine.is_null());
    let order = ApexOrderC {
        order_id: 501,
        trader_id: 17,
        symbol_id: 23,
        side: 0,
        order_type: 0,
        tif: 0,
        stp_mode: 0,
        price: 1234,
        qty: 9,
        timestamp_ns: 501,
    };

    unsafe {
        assert_eq!(apex_engine_submit_order(engine, &order), 0);
        let mut before = MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, order.symbol_id, before.as_mut_ptr()),
            0
        );
        let before = before.assume_init();

        // A missing symbol must not overwrite an already initialized result.
        let mut missing_symbol_output = MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(
                engine,
                order.symbol_id,
                missing_symbol_output.as_mut_ptr()
            ),
            0
        );
        let mut missing_symbol_output = missing_symbol_output.assume_init();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, order.symbol_id + 1, &mut missing_symbol_output),
            -2
        );
        assert_eq!(missing_symbol_output.symbol_id, before.symbol_id);
        assert_eq!(missing_symbol_output.sequence, before.sequence);
        assert_eq!(missing_symbol_output.timestamp_ns, before.timestamp_ns);
        assert_eq!(missing_symbol_output.bid_count, before.bid_count);
        assert_eq!(missing_symbol_output.ask_count, before.ask_count);
        for (actual, expected) in missing_symbol_output.bids.iter().zip(before.bids.iter()) {
            assert_eq!(
                (actual.price, actual.qty, actual.order_count),
                (expected.price, expected.qty, expected.order_count)
            );
        }
        for (actual, expected) in missing_symbol_output.asks.iter().zip(before.asks.iter()) {
            assert_eq!(
                (actual.price, actual.qty, actual.order_count),
                (expected.price, expected.qty, expected.order_count)
            );
        }

        // Null output is rejected before symbol lookup, even for a missing
        // symbol. Neither failure may change the existing live order book.
        for symbol_id in [order.symbol_id, order.symbol_id + 1, order.symbol_id] {
            assert_eq!(
                apex_engine_get_l2_snapshot(engine, symbol_id, ptr::null_mut()),
                -1
            );
        }

        let mut after = MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, order.symbol_id, after.as_mut_ptr()),
            0
        );
        let after = after.assume_init();
        assert_eq!(after.symbol_id, before.symbol_id);
        assert_eq!(after.sequence, before.sequence);
        assert_eq!(after.timestamp_ns, before.timestamp_ns);
        assert_eq!(after.bid_count, before.bid_count);
        assert_eq!(after.ask_count, before.ask_count);
        for (actual, expected) in after.bids.iter().zip(before.bids.iter()) {
            assert_eq!(
                (actual.price, actual.qty, actual.order_count),
                (expected.price, expected.qty, expected.order_count)
            );
        }
        for (actual, expected) in after.asks.iter().zip(before.asks.iter()) {
            assert_eq!(
                (actual.price, actual.qty, actual.order_count),
                (expected.price, expected.qty, expected.order_count)
            );
        }
        assert_eq!(after.bid_count, 1);
        assert_eq!(after.bids[0].price, order.price);
        assert_eq!(after.bids[0].qty, order.qty);
        apex_engine_destroy(engine);
    }
}
