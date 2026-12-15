//! Invalid C ABI submissions must not alter another live engine handle.
use apex_match::ffi::{
    apex_engine_cancel_order, apex_engine_create, apex_engine_destroy, apex_engine_get_l2_snapshot,
    apex_engine_submit_order, ApexL2SnapshotC, ApexOrderC,
};
use std::mem::MaybeUninit;

#[test]
fn invalid_order_on_one_handle_preserves_other_handle_and_recovery() {
    let first = apex_engine_create(16);
    let second = apex_engine_create(16);
    assert!(!first.is_null());
    assert!(!second.is_null());
    assert_ne!(first, second);

    let order = ApexOrderC {
        order_id: 901,
        trader_id: 12,
        symbol_id: 37,
        side: 0,
        order_type: 0,
        tif: 0,
        stp_mode: 0,
        price: 12_500,
        qty: 6,
        timestamp_ns: 1,
    };
    let mut invalid = ApexOrderC {
        side: u8::MAX,
        ..order
    };
    let mut storage = MaybeUninit::<ApexL2SnapshotC>::uninit();

    unsafe {
        assert_eq!(apex_engine_submit_order(second, &order), 0);
        assert_eq!(apex_engine_submit_order(first, &invalid), -1);
        assert_eq!(
            apex_engine_get_l2_snapshot(second, order.symbol_id, storage.as_mut_ptr()),
            0
        );
        let snapshot = storage.as_ptr().read();
        assert_eq!(snapshot.bid_count, 1);
        assert_eq!(snapshot.bids[0].price, order.price);
        assert_eq!(snapshot.bids[0].qty, order.qty);

        // Rejection must not insert any liquidity into the invalid order's book.
        assert_eq!(
            apex_engine_get_l2_snapshot(first, order.symbol_id, storage.as_mut_ptr()),
            0
        );
        let rejected_book = storage.as_ptr().read();
        assert_eq!(rejected_book.bid_count, 0);
        assert_eq!(rejected_book.ask_count, 0);

        // Invalid input must not poison the first handle for subsequent valid work.
        invalid.side = 0;
        assert_eq!(apex_engine_submit_order(first, &invalid), 0);
        assert_eq!(
            apex_engine_cancel_order(first, invalid.symbol_id, invalid.order_id),
            0
        );
        apex_engine_destroy(first);

        assert_eq!(
            apex_engine_get_l2_snapshot(second, order.symbol_id, storage.as_mut_ptr()),
            0
        );
        let surviving = storage.as_ptr().read();
        assert_eq!(surviving.bid_count, 1);
        assert_eq!(surviving.bids[0].qty, order.qty);
        assert_eq!(
            apex_engine_cancel_order(second, order.symbol_id, order.order_id),
            0
        );
        assert_eq!(
            apex_engine_get_l2_snapshot(second, order.symbol_id, storage.as_mut_ptr()),
            0
        );
        let cancelled_book = storage.as_ptr().read();
        assert_eq!(cancelled_book.bid_count, 0);
        assert_eq!(cancelled_book.ask_count, 0);
        apex_engine_destroy(second);
    }
}
