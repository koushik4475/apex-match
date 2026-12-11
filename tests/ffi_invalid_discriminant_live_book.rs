//! Invalid C ABI order discriminants must not mutate a live resting order.
//! Exercise each byte field at its first invalid value and at u8::MAX.

use apex_match::ffi::{
    apex_engine_cancel_order, apex_engine_create, apex_engine_destroy, apex_engine_get_l2_snapshot,
    apex_engine_submit_order, ApexL2SnapshotC, ApexOrderC,
};
use std::mem::MaybeUninit;

#[test]
fn invalid_order_discriminants_preserve_existing_liquidity() {
    let engine = apex_engine_create(16);
    assert!(!engine.is_null());
    let resting = ApexOrderC {
        order_id: 701,
        trader_id: 10,
        symbol_id: 27,
        side: 0,
        order_type: 0,
        tif: 0,
        stp_mode: 0,
        price: 12_000,
        qty: 9,
        timestamp_ns: 1,
    };

    unsafe {
        assert_eq!(apex_engine_submit_order(engine, &resting), 0);
        let mut before = MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, resting.symbol_id, before.as_mut_ptr()),
            0
        );
        let before = before.assume_init();
        assert_eq!(before.bid_count, 1);

        for (field, invalid) in [
            (0_u8, 2_u8),
            (0, u8::MAX),
            (1, 5),
            (1, u8::MAX),
            (2, 4),
            (2, u8::MAX),
            (3, 4),
            (3, u8::MAX),
        ] {
            let mut rejected = ApexOrderC {
                order_id: 702,
                trader_id: 11,
                symbol_id: resting.symbol_id,
                side: 1,
                order_type: 0,
                tif: 0,
                stp_mode: 0,
                price: resting.price,
                qty: resting.qty,
                timestamp_ns: 2,
            };
            match field {
                0 => rejected.side = invalid,
                1 => rejected.order_type = invalid,
                2 => rejected.tif = invalid,
                3 => rejected.stp_mode = invalid,
                _ => unreachable!(),
            }
            assert_eq!(apex_engine_submit_order(engine, &rejected), -1);
            let mut after = MaybeUninit::<ApexL2SnapshotC>::uninit();
            assert_eq!(
                apex_engine_get_l2_snapshot(engine, resting.symbol_id, after.as_mut_ptr()),
                0
            );
            let after = after.assume_init();
            assert_eq!(after.sequence, before.sequence);
            assert_eq!(after.bid_count, before.bid_count);
            assert_eq!(after.ask_count, before.ask_count);
            assert_eq!(after.bids[0].price, before.bids[0].price);
            assert_eq!(after.bids[0].qty, before.bids[0].qty);
            assert_eq!(after.bids[0].order_count, before.bids[0].order_count);
        }

        assert_eq!(
            apex_engine_cancel_order(engine, resting.symbol_id, resting.order_id),
            0
        );
        apex_engine_destroy(engine);
    }
}
