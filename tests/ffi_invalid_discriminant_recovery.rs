//! Malformed C enum discriminants must be rejected before mutating a live book.
use apex_match::ffi::{
    apex_engine_create, apex_engine_destroy, apex_engine_get_l2_snapshot, apex_engine_submit_order,
    ApexL2SnapshotC, ApexOrderC,
};

#[test]
fn ffi_invalid_discriminants_preserve_existing_orders_and_allow_recovery() {
    let engine = apex_engine_create(128);
    assert!(!engine.is_null());

    unsafe {
        let mut order = ApexOrderC {
            order_id: 1,
            trader_id: 7,
            symbol_id: 42,
            side: 0,
            order_type: 0,
            tif: 0,
            stp_mode: 0,
            price: 10_000,
            qty: 5,
            timestamp_ns: 1,
        };
        assert_eq!(apex_engine_submit_order(engine, &order), 0);

        // Each malformed field must be rejected independently, without
        // accepting an order or poisoning the engine for subsequent calls.
        for field in 0..4 {
            order.order_id += 1;
            match field {
                0 => order.side = u8::MAX,
                1 => order.order_type = u8::MAX,
                2 => order.tif = u8::MAX,
                _ => order.stp_mode = u8::MAX,
            }
            assert_eq!(apex_engine_submit_order(engine, &order), -1);
            order.side = 0;
            order.order_type = 0;
            order.tif = 0;
            order.stp_mode = 0;
        }

        let mut snapshot = std::mem::MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, 42, snapshot.as_mut_ptr()),
            0
        );
        let snapshot = snapshot.assume_init();
        assert_eq!(snapshot.bid_count, 1);
        assert_eq!(snapshot.ask_count, 0);
        assert_eq!(snapshot.bids[0].price, 10_000);
        assert_eq!(snapshot.bids[0].qty, 5);
        assert_eq!(snapshot.bids[0].order_count, 1);

        order.order_id += 1;
        order.price = 9_999;
        assert_eq!(apex_engine_submit_order(engine, &order), 0);
        let mut recovered = std::mem::MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, 42, recovered.as_mut_ptr()),
            0
        );
        let recovered = recovered.assume_init();
        assert_eq!(recovered.bid_count, 2);
        assert_eq!(recovered.bids[0].price, 10_000);
        assert_eq!(recovered.bids[1].price, 9_999);
        apex_engine_destroy(engine);
    }
}
