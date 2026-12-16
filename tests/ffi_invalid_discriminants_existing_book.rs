//! Malformed enum discriminants must not alter an already populated order book.
use apex_match::ffi::{
    apex_engine_cancel_order, apex_engine_create, apex_engine_destroy, apex_engine_get_l2_snapshot,
    apex_engine_submit_order, ApexL2SnapshotC, ApexOrderC,
};
use std::mem::MaybeUninit;

#[test]
fn malformed_enum_fields_preserve_existing_liquidity() {
    let engine = apex_engine_create(16);
    assert!(!engine.is_null());
    let valid = ApexOrderC {
        order_id: 1801,
        trader_id: 19,
        symbol_id: 72,
        side: 0,
        order_type: 0,
        tif: 0,
        stp_mode: 0,
        price: 42_000,
        qty: 3,
        timestamp_ns: 1,
    };
    let mut storage = MaybeUninit::<ApexL2SnapshotC>::uninit();
    unsafe {
        assert_eq!(apex_engine_submit_order(engine, &valid), 0);
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, valid.symbol_id, storage.as_mut_ptr()),
            0
        );
        let before = storage.as_ptr().read();
        assert_eq!(before.bid_count, 1);
        assert_eq!(before.bids[0].qty, valid.qty);

        for field in 0..4 {
            let mut malformed = ApexOrderC {
                order_id: valid.order_id + 1 + field,
                ..valid
            };
            match field {
                0 => malformed.side = u8::MAX,
                1 => malformed.order_type = u8::MAX,
                2 => malformed.tif = u8::MAX,
                _ => malformed.stp_mode = u8::MAX,
            }
            assert_eq!(apex_engine_submit_order(engine, &malformed), -1);
            assert_eq!(
                apex_engine_get_l2_snapshot(engine, valid.symbol_id, storage.as_mut_ptr()),
                0
            );
            let after = storage.as_ptr().read();
            assert_eq!(after.bid_count, before.bid_count);
            assert_eq!(after.ask_count, before.ask_count);
            assert_eq!(after.bids[0].price, before.bids[0].price);
            assert_eq!(after.bids[0].qty, before.bids[0].qty);
            assert_eq!(after.bids[0].order_count, before.bids[0].order_count);
        }
        assert_eq!(
            apex_engine_cancel_order(engine, valid.symbol_id, valid.order_id),
            0
        );
        apex_engine_destroy(engine);
    }
}
