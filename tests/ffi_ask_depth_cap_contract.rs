//! Regression for the public C ABI's bounded ask-side L2 snapshot.
//! Uses a uniquely owned handle and initialized output storage.

use apex_match::ffi::{
    apex_engine_create, apex_engine_destroy, apex_engine_get_l2_snapshot, apex_engine_submit_order,
    ApexL2SnapshotC, ApexOrderC,
};

#[test]
fn ffi_l2_snapshot_retains_fifty_best_asks_from_fifty_one_levels() {
    let engine = apex_engine_create(128);
    assert!(!engine.is_null());
    unsafe {
        for index in 0..51_u64 {
            let order = ApexOrderC {
                order_id: index + 1,
                trader_id: 7,
                symbol_id: 42,
                side: 1,
                order_type: 0,
                tif: 0,
                stp_mode: 0,
                price: 10_000 + index,
                qty: index + 1,
                timestamp_ns: index + 1,
            };
            assert_eq!(apex_engine_submit_order(engine, &order), 0);
        }

        let mut snapshot = std::mem::MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, 42, snapshot.as_mut_ptr()),
            0
        );
        let snapshot = snapshot.assume_init();
        assert_eq!(snapshot.symbol_id, 42);
        assert_eq!(snapshot.bid_count, 0);
        assert_eq!(snapshot.ask_count, 50);
        for (index, level) in snapshot.asks.iter().enumerate() {
            assert_eq!(level.price, 10_000 + index as u64);
            assert_eq!(level.qty, index as u64 + 1);
            assert_eq!(level.order_count, 1);
        }
        apex_engine_destroy(engine);
    }
}
