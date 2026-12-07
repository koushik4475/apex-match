//! Public C ABI contract regression: failed snapshot lookups must not clobber
//! caller-owned output buffers, including when the engine handle is valid.
use apex_match::ffi::{
    apex_engine_create, apex_engine_destroy, apex_engine_get_l2_snapshot, apex_engine_submit_order,
    ApexL2LevelC, ApexL2SnapshotC, ApexOrderC,
};

#[test]
fn missing_symbol_snapshot_preserves_output_and_engine_remains_usable() {
    let engine = apex_engine_create(16);
    assert!(!engine.is_null());

    let level = ApexL2LevelC {
        price: 777,
        qty: 888,
        order_count: 999,
    };
    let mut output = ApexL2SnapshotC {
        symbol_id: 42,
        sequence: 123,
        timestamp_ns: 456,
        bid_count: 7,
        ask_count: 8,
        bids: std::array::from_fn(|_| ApexL2LevelC { ..level }),
        asks: std::array::from_fn(|_| ApexL2LevelC { ..level }),
    };

    unsafe {
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, 987_654, &mut output),
            -2
        );
    }
    assert_eq!(
        (output.symbol_id, output.sequence, output.timestamp_ns),
        (42, 123, 456)
    );
    assert_eq!((output.bid_count, output.ask_count), (7, 8));
    for entry in output.bids.iter().chain(output.asks.iter()) {
        assert_eq!((entry.price, entry.qty, entry.order_count), (777, 888, 999));
    }

    let order = ApexOrderC {
        order_id: 101,
        trader_id: 7,
        symbol_id: 1,
        side: 0,
        order_type: 0,
        tif: 0,
        stp_mode: 0,
        price: 10_000,
        qty: 2,
        timestamp_ns: 1,
    };
    unsafe {
        assert_eq!(apex_engine_submit_order(engine, &order), 0);
        assert_eq!(apex_engine_get_l2_snapshot(engine, 1, &mut output), 0);
        apex_engine_destroy(engine);
    }
    assert_eq!(output.symbol_id, 1);
    assert_eq!(output.bid_count, 1);
    assert_eq!(output.bids[0].price, 10_000);
    assert_eq!(output.bids[0].qty, 2);
}
