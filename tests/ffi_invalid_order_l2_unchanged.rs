//! Invalid C ABI order discriminants must not alter existing L2 liquidity.
//! All calls use one live, exclusively owned engine handle.
use apex_match::ffi::{
    apex_engine_create, apex_engine_destroy, apex_engine_get_l2_snapshot, apex_engine_submit_order,
    ApexL2SnapshotC, ApexOrderC,
};

#[test]
fn invalid_order_discriminants_leave_existing_l2_unchanged() {
    let engine = apex_engine_create(16);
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
            qty: 3,
            timestamp_ns: 1,
        };
        assert_eq!(apex_engine_submit_order(engine, &order), 0);
        let mut before = std::mem::MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, 42, before.as_mut_ptr()),
            0
        );
        let before = before.assume_init();

        order.order_id = 2;
        for (field, invalid) in [(0, 2_u8), (1, 5), (2, 4), (3, 4)] {
            match field {
                0 => order.side = invalid,
                1 => order.order_type = invalid,
                2 => order.tif = invalid,
                _ => order.stp_mode = invalid,
            }
            assert_eq!(apex_engine_submit_order(engine, &order), -1);
            order.side = 0;
            order.order_type = 0;
            order.tif = 0;
            order.stp_mode = 0;
        }

        let mut after = std::mem::MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, 42, after.as_mut_ptr()),
            0
        );
        let after = after.assume_init();
        assert_eq!(after.symbol_id, before.symbol_id);
        assert_eq!(after.sequence, before.sequence);
        assert_eq!(after.timestamp_ns, before.timestamp_ns);
        assert_eq!(after.bid_count, before.bid_count);
        assert_eq!(after.ask_count, before.ask_count);
        assert_eq!(after.bids[0].price, before.bids[0].price);
        assert_eq!(after.bids[0].qty, before.bids[0].qty);
        assert_eq!(after.bids[0].order_count, before.bids[0].order_count);
        apex_engine_destroy(engine);
    }
}
