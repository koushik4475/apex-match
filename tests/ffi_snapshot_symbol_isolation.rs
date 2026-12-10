//! C ABI snapshots must remain isolated between symbols on the same engine.
use apex_match::ffi::{
    apex_engine_cancel_order, apex_engine_create, apex_engine_destroy, apex_engine_get_l2_snapshot,
    apex_engine_submit_order, ApexL2SnapshotC, ApexOrderC,
};
use std::mem::MaybeUninit;

fn bid(order_id: u64, symbol_id: u32, price: u64) -> ApexOrderC {
    ApexOrderC {
        order_id,
        trader_id: 7,
        symbol_id,
        side: 0,
        order_type: 0,
        tif: 0,
        stp_mode: 0,
        price,
        qty: 3,
        timestamp_ns: order_id,
    }
}

unsafe fn snapshot(engine: *mut std::ffi::c_void, symbol_id: u32) -> ApexL2SnapshotC {
    let mut out = MaybeUninit::<ApexL2SnapshotC>::uninit();
    assert_eq!(
        apex_engine_get_l2_snapshot(engine, symbol_id, out.as_mut_ptr()),
        0
    );
    out.assume_init()
}

#[test]
fn cancelling_one_symbol_does_not_change_other_symbol_snapshot() {
    let engine = apex_engine_create(16);
    assert!(!engine.is_null());
    let first = bid(100, 11, 1000);
    let second = bid(101, 22, 2000);
    unsafe {
        assert_eq!(apex_engine_submit_order(engine, &first), 0);
        assert_eq!(apex_engine_submit_order(engine, &second), 0);

        let before = snapshot(engine, second.symbol_id);
        assert_eq!(before.symbol_id, second.symbol_id);
        assert_eq!(before.bid_count, 1);
        assert_eq!(before.bids[0].price, second.price);
        assert_eq!(before.bids[0].qty, second.qty);
        assert_eq!(before.bids[0].order_count, 1);

        assert_eq!(
            apex_engine_cancel_order(engine, first.symbol_id, first.order_id),
            0
        );
        let emptied = snapshot(engine, first.symbol_id);
        assert_eq!(emptied.bid_count, 0);
        assert_eq!(emptied.ask_count, 0);
        assert!(emptied
            .bids
            .iter()
            .chain(emptied.asks.iter())
            .all(|level| { level.price == 0 && level.qty == 0 && level.order_count == 0 }));

        let after = snapshot(engine, second.symbol_id);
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
        apex_engine_destroy(engine);
    }
}

#[test]
fn repeated_snapshot_reads_do_not_advance_book_sequence() {
    for capacity in [1, 3, 17] {
        let engine = apex_engine_create(capacity);
        assert!(!engine.is_null());
        let order = bid(201, 33, 1500);
        unsafe {
            assert_eq!(apex_engine_submit_order(engine, &order), 0);
            let initial = snapshot(engine, order.symbol_id);
            assert_eq!(initial.bid_count, 1);
            assert_eq!(initial.bids[0].price, order.price);
            assert_eq!(initial.bids[0].qty, order.qty);

            for _ in 0..4 {
                let again = snapshot(engine, order.symbol_id);
                assert_eq!(again.symbol_id, initial.symbol_id);
                assert_eq!(again.sequence, initial.sequence);
                assert_eq!(again.timestamp_ns, initial.timestamp_ns);
                assert_eq!(again.bid_count, initial.bid_count);
                assert_eq!(again.ask_count, initial.ask_count);
                for (actual, expected) in again.bids.iter().zip(initial.bids.iter()) {
                    assert_eq!(
                        (actual.price, actual.qty, actual.order_count),
                        (expected.price, expected.qty, expected.order_count)
                    );
                }
                for (actual, expected) in again.asks.iter().zip(initial.asks.iter()) {
                    assert_eq!(
                        (actual.price, actual.qty, actual.order_count),
                        (expected.price, expected.qty, expected.order_count)
                    );
                }
            }
            apex_engine_destroy(engine);
        }
    }
}
