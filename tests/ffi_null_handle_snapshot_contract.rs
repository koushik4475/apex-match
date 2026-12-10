//! Null engine handles must reject snapshot reads without touching caller storage.
use apex_match::ffi::{
    apex_engine_create, apex_engine_destroy, apex_engine_get_l2_snapshot, apex_engine_submit_order,
    ApexL2SnapshotC, ApexOrderC,
};
use std::mem::MaybeUninit;
use std::ptr;

#[test]
fn null_engine_snapshot_preserves_initialized_output_and_live_engine() {
    let engine = apex_engine_create(3);
    assert!(!engine.is_null());
    let order = ApexOrderC {
        order_id: 901,
        trader_id: 7,
        symbol_id: 42,
        side: 0,
        order_type: 0,
        tif: 0,
        stp_mode: 0,
        price: 250,
        qty: 4,
        timestamp_ns: 901,
    };

    unsafe {
        assert_eq!(apex_engine_submit_order(engine, &order), 0);
        let mut initial = MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, order.symbol_id, initial.as_mut_ptr()),
            0
        );
        let initial = initial.assume_init();

        let mut output = MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, order.symbol_id, output.as_mut_ptr()),
            0
        );
        let mut output = output.assume_init();

        for symbol in [order.symbol_id, order.symbol_id + 1] {
            assert_eq!(
                apex_engine_get_l2_snapshot(ptr::null_mut(), symbol, &mut output),
                -1
            );
            assert_eq!(output.symbol_id, initial.symbol_id);
            assert_eq!(output.sequence, initial.sequence);
            assert_eq!(output.timestamp_ns, initial.timestamp_ns);
            assert_eq!(output.bid_count, initial.bid_count);
            assert_eq!(output.ask_count, initial.ask_count);
            for (actual, expected) in output.bids.iter().zip(initial.bids.iter()) {
                assert_eq!(
                    (actual.price, actual.qty, actual.order_count),
                    (expected.price, expected.qty, expected.order_count)
                );
            }
            for (actual, expected) in output.asks.iter().zip(initial.asks.iter()) {
                assert_eq!(
                    (actual.price, actual.qty, actual.order_count),
                    (expected.price, expected.qty, expected.order_count)
                );
            }
        }

        // A null engine must not affect an independently live engine.
        let mut after = MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, order.symbol_id, after.as_mut_ptr()),
            0
        );
        let after = after.assume_init();
        assert_eq!(after.sequence, initial.sequence);
        assert_eq!(after.bid_count, 1);
        assert_eq!(after.bids[0].price, order.price);
        assert_eq!(after.bids[0].qty, order.qty);
        apex_engine_destroy(engine);
    }
}
