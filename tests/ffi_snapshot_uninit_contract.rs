//! Snapshot C ABI may initialize previously uninitialized caller-owned output.
use apex_match::ffi::{
    apex_engine_cancel_order, apex_engine_create, apex_engine_destroy, apex_engine_get_l2_snapshot,
    apex_engine_submit_order, ApexL2SnapshotC, ApexOrderC,
};
use std::mem::MaybeUninit;

#[test]
fn snapshot_initializes_uninitialized_output_and_preserves_failure_storage() {
    let engine = apex_engine_create(3);
    assert!(!engine.is_null());
    let order = ApexOrderC {
        order_id: 912,
        trader_id: 2,
        symbol_id: 31,
        side: 0,
        order_type: 0,
        tif: 0,
        stp_mode: 0,
        price: 105,
        qty: 4,
        timestamp_ns: 10,
    };
    let mut output = MaybeUninit::<ApexL2SnapshotC>::uninit();
    unsafe {
        assert_eq!(apex_engine_submit_order(engine, &order), 0);
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, order.symbol_id, output.as_mut_ptr()),
            0
        );
        let snapshot = output.assume_init();
        assert_eq!(snapshot.symbol_id, order.symbol_id);
        assert_eq!(snapshot.bid_count, 1);
        assert_eq!(snapshot.ask_count, 0);
        assert_eq!(snapshot.bids[0].price, order.price);
        assert_eq!(snapshot.bids[0].qty, order.qty);
        assert_eq!(snapshot.bids[0].order_count, 1);
        assert!(snapshot.bids[1..]
            .iter()
            .all(|level| level.price == 0 && level.qty == 0 && level.order_count == 0));
        assert!(snapshot
            .asks
            .iter()
            .all(|level| level.price == 0 && level.qty == 0 && level.order_count == 0));
        let mut missing = MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, 999, missing.as_mut_ptr()),
            -2
        );
        // Do not assume_init() after failure: the output is intentionally untouched.
        // A separately initialized output must retain its prior values on error.
        let mut preserved = snapshot;
        let prior_symbol = preserved.symbol_id;
        let prior_sequence = preserved.sequence;
        let prior_timestamp = preserved.timestamp_ns;
        let prior_bid_count = preserved.bid_count;
        let prior_ask_count = preserved.ask_count;
        let prior_bids: Vec<_> = preserved
            .bids
            .iter()
            .map(|level| (level.price, level.qty, level.order_count))
            .collect();
        let prior_asks: Vec<_> = preserved
            .asks
            .iter()
            .map(|level| (level.price, level.qty, level.order_count))
            .collect();
        assert_eq!(apex_engine_get_l2_snapshot(engine, 999, &mut preserved), -2);
        assert_eq!(preserved.symbol_id, prior_symbol);
        assert_eq!(preserved.sequence, prior_sequence);
        assert_eq!(preserved.timestamp_ns, prior_timestamp);
        assert_eq!(preserved.bid_count, prior_bid_count);
        assert_eq!(preserved.ask_count, prior_ask_count);
        for (actual, expected) in preserved.bids.iter().zip(prior_bids.iter()) {
            assert_eq!(actual.price, expected.0);
            assert_eq!(actual.qty, expected.1);
            assert_eq!(actual.order_count, expected.2);
        }
        for (actual, expected) in preserved.asks.iter().zip(prior_asks.iter()) {
            assert_eq!(actual.price, expected.0);
            assert_eq!(actual.qty, expected.1);
            assert_eq!(actual.order_count, expected.2);
        }
        // A successful snapshot after cancelling the final order must fully
        // initialize fresh output and clear all previously occupied levels.
        assert_eq!(
            apex_engine_cancel_order(engine, order.symbol_id, order.order_id),
            0
        );
        let mut empty = MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, order.symbol_id, empty.as_mut_ptr()),
            0
        );
        let empty = empty.assume_init();
        assert_eq!(empty.symbol_id, order.symbol_id);
        assert_eq!(empty.bid_count, 0);
        assert_eq!(empty.ask_count, 0);
        assert!(empty
            .bids
            .iter()
            .all(|level| level.price == 0 && level.qty == 0 && level.order_count == 0));
        assert!(empty
            .asks
            .iter()
            .all(|level| level.price == 0 && level.qty == 0 && level.order_count == 0));
        // Exercise the ask side with a separate uninitialized C output buffer.
        let mut ask = order;
        ask.order_id = 913;
        ask.side = 1;
        assert_eq!(apex_engine_submit_order(engine, &ask), 0);
        let mut ask_output = MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, ask.symbol_id, ask_output.as_mut_ptr()),
            0
        );
        let ask_snapshot = ask_output.assume_init();
        assert_eq!(ask_snapshot.bid_count, 0);
        assert_eq!(ask_snapshot.ask_count, 1);
        assert_eq!(ask_snapshot.asks[0].price, ask.price);
        assert_eq!(ask_snapshot.asks[0].qty, ask.qty);
        assert_eq!(ask_snapshot.asks[0].order_count, 1);
        assert!(ask_snapshot
            .bids
            .iter()
            .all(|level| level.price == 0 && level.qty == 0 && level.order_count == 0));
        assert!(ask_snapshot.asks[1..]
            .iter()
            .all(|level| level.price == 0 && level.qty == 0 && level.order_count == 0));
        assert_eq!(
            apex_engine_cancel_order(engine, ask.symbol_id, ask.order_id),
            0
        );
        // Cancelling the ask must also leave a fully initialized, empty book.
        let mut after_ask_cancel = MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, ask.symbol_id, after_ask_cancel.as_mut_ptr()),
            0
        );
        let after_ask_cancel = after_ask_cancel.assume_init();
        assert_eq!(after_ask_cancel.symbol_id, ask.symbol_id);
        assert_eq!(after_ask_cancel.bid_count, 0);
        assert_eq!(after_ask_cancel.ask_count, 0);
        assert!(after_ask_cancel
            .bids
            .iter()
            .chain(after_ask_cancel.asks.iter())
            .all(|level| { level.price == 0 && level.qty == 0 && level.order_count == 0 }));
        apex_engine_destroy(engine);
    }
}
