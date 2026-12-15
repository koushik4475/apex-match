//! Invalid C ABI discriminants must be rejected before touching live liquidity.
use apex_match::ffi::{
    apex_engine_create, apex_engine_destroy, apex_engine_get_l2_snapshot, apex_engine_submit_order,
    ApexL2SnapshotC, ApexOrderC,
};
use std::mem::MaybeUninit;

#[test]
fn invalid_discriminants_preserve_resting_liquidity() {
    let engine = apex_engine_create(16);
    assert!(!engine.is_null());
    let valid = ApexOrderC {
        order_id: 501,
        trader_id: 17,
        symbol_id: 71,
        side: 0,
        order_type: 0,
        tif: 0,
        stp_mode: 0,
        price: 10_000,
        qty: 7,
        timestamp_ns: 1,
    };
    let mut snapshot = MaybeUninit::<ApexL2SnapshotC>::uninit();
    unsafe {
        assert_eq!(apex_engine_submit_order(engine, &valid), 0);
        for field in 0..4 {
            let mut invalid = ApexOrderC {
                order_id: 502 + field,
                ..valid
            };
            match field {
                0 => invalid.side = u8::MAX,
                1 => invalid.order_type = u8::MAX,
                2 => invalid.tif = u8::MAX,
                _ => invalid.stp_mode = u8::MAX,
            }
            assert_eq!(apex_engine_submit_order(engine, &invalid), -1);
            assert_eq!(
                apex_engine_get_l2_snapshot(engine, valid.symbol_id, snapshot.as_mut_ptr()),
                0
            );
            let book = snapshot.as_ptr().read();
            assert_eq!(book.bid_count, 1);
            assert_eq!(book.ask_count, 0);
            assert_eq!(book.bids[0].price, valid.price);
            assert_eq!(book.bids[0].qty, valid.qty);
            assert_eq!(book.bids[0].order_count, 1);
        }
        apex_engine_destroy(engine);
    }
}
