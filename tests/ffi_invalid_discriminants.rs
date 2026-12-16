//! Every malformed C ABI enum discriminant must be rejected before book creation.
use apex_match::ffi::{
    apex_engine_cancel_order, apex_engine_create, apex_engine_destroy, apex_engine_get_l2_snapshot,
    apex_engine_submit_order, ApexL2SnapshotC, ApexOrderC,
};
use std::mem::MaybeUninit;

#[test]
fn malformed_enum_fields_do_not_mutate_book_and_valid_order_recovers() {
    let engine = apex_engine_create(16);
    assert!(!engine.is_null());
    let valid = ApexOrderC {
        order_id: 1701,
        trader_id: 19,
        symbol_id: 71,
        side: 0,
        order_type: 0,
        tif: 0,
        stp_mode: 0,
        price: 42_000,
        qty: 3,
        timestamp_ns: 1,
    };
    let mut snapshot = MaybeUninit::<ApexL2SnapshotC>::uninit();
    unsafe {
        for field in 0..4 {
            let mut malformed = ApexOrderC { ..valid };
            match field {
                0 => malformed.side = u8::MAX,
                1 => malformed.order_type = u8::MAX,
                2 => malformed.tif = u8::MAX,
                _ => malformed.stp_mode = u8::MAX,
            }
            assert_eq!(apex_engine_submit_order(engine, &malformed), -1);
            // A rejected first order must not create a book or initialize output.
            assert_eq!(
                apex_engine_get_l2_snapshot(engine, valid.symbol_id, snapshot.as_mut_ptr()),
                -2
            );
        }
        assert_eq!(apex_engine_submit_order(engine, &valid), 0);
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, valid.symbol_id, snapshot.as_mut_ptr()),
            0
        );
        let book = snapshot.as_ptr().read();
        assert_eq!(book.bid_count, 1);
        assert_eq!(book.ask_count, 0);
        assert_eq!(book.bids[0].qty, valid.qty);
        assert_eq!(
            apex_engine_cancel_order(engine, valid.symbol_id, valid.order_id),
            0
        );
        apex_engine_destroy(engine);
    }
}
