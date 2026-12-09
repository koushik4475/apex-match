//! Single-owner C ABI regression for independent symbols in one engine.
//! This does not authorize concurrent access or forged/dangling handles.

use apex_match::ffi::{
    apex_engine_cancel_order, apex_engine_create, apex_engine_destroy, apex_engine_get_l2_snapshot,
    apex_engine_submit_order, ApexL2SnapshotC, ApexOrderC,
};

#[test]
fn cancelling_one_symbol_does_not_mutate_another_symbols_book() {
    for capacity in [1_usize, 3, 17] {
        let engine = apex_engine_create(capacity);
        assert!(!engine.is_null());
        let bid = ApexOrderC {
            order_id: 701,
            trader_id: 7,
            symbol_id: 42,
            side: 0,
            order_type: 0,
            tif: 0,
            stp_mode: 0,
            price: 100,
            qty: 2,
            timestamp_ns: 1,
        };
        let ask = ApexOrderC {
            order_id: 701,
            symbol_id: 43,
            side: 1,
            price: 120,
            qty: 3,
            ..bid
        };
        unsafe {
            assert_eq!(apex_engine_submit_order(engine, &bid), 0);
            assert_eq!(apex_engine_submit_order(engine, &ask), 0);
            let mut snapshot: ApexL2SnapshotC = std::mem::zeroed();
            assert_eq!(
                apex_engine_get_l2_snapshot(engine, ask.symbol_id, &mut snapshot),
                0
            );
            assert_eq!(snapshot.bid_count, 0);
            assert_eq!(snapshot.ask_count, 1);
            assert_eq!(snapshot.asks[0].price, ask.price);
            assert_eq!(snapshot.asks[0].qty, ask.qty);
            let ask_sequence = snapshot.sequence;

            assert_eq!(
                apex_engine_cancel_order(engine, bid.symbol_id, bid.order_id),
                0
            );
            assert_eq!(
                apex_engine_get_l2_snapshot(engine, bid.symbol_id, &mut snapshot),
                0
            );
            assert_eq!(snapshot.bid_count, 0);
            assert_eq!(snapshot.ask_count, 0);
            assert_eq!(
                apex_engine_get_l2_snapshot(engine, ask.symbol_id, &mut snapshot),
                0
            );
            assert_eq!(snapshot.sequence, ask_sequence);
            assert_eq!(snapshot.bid_count, 0);
            assert_eq!(snapshot.ask_count, 1);
            assert_eq!(snapshot.asks[0].price, ask.price);
            assert_eq!(snapshot.asks[0].qty, ask.qty);

            assert_eq!(
                apex_engine_cancel_order(engine, ask.symbol_id, ask.order_id),
                0
            );
            apex_engine_destroy(engine);
        }
    }
}
