//! Regression: rejected direct FFI submissions cannot advance observable L2 sequence.
use apex_match::ffi::{
    apex_engine_cancel_order, apex_engine_create, apex_engine_destroy, apex_engine_get_l2_snapshot,
    apex_engine_submit_order, ApexL2SnapshotC, ApexOrderC,
};
use std::mem::MaybeUninit;

#[test]
fn rejected_duplicate_and_invalid_orders_preserve_l2_sequence() {
    let engine = apex_engine_create(16);
    assert!(!engine.is_null());
    let resting = ApexOrderC {
        order_id: 1601,
        trader_id: 41,
        symbol_id: 13,
        side: 0,
        order_type: 0,
        tif: 0,
        stp_mode: 0,
        price: 1000,
        qty: 7,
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

        // Duplicate ID is a book-level error, not merely an invalid C enum.
        assert_eq!(apex_engine_submit_order(engine, &resting), -2);
        // Zero quantity is rejected by risk or book validation.
        let invalid = ApexOrderC {
            order_id: 1602,
            qty: 0,
            ..resting
        };
        assert_ne!(apex_engine_submit_order(engine, &invalid), 0);

        // A zero-priced limit order must be rejected before sequence mutation.
        let invalid_price = ApexOrderC {
            order_id: 1603,
            price: 0,
            ..resting
        };
        assert_eq!(apex_engine_submit_order(engine, &invalid_price), -2);
        // Repeating the same invalid submission must neither consume its ID
        // nor mutate the book before the corrected retry below.
        assert_eq!(apex_engine_submit_order(engine, &invalid_price), -2);

        // Rejection on the ask side must likewise leave the resting bid intact.
        let invalid_ask = ApexOrderC {
            order_id: 1604,
            side: 1,
            price: 0,
            ..resting
        };
        assert_eq!(apex_engine_submit_order(engine, &invalid_ask), -2);
        // Repeated invalid asks must not consume the ID or mutate the bid.
        assert_eq!(apex_engine_submit_order(engine, &invalid_ask), -2);

        // Zero quantity on the ask side must also be rejected without
        // mutating the surviving bid or reserving the rejected order ID.
        let invalid_ask_quantity = ApexOrderC {
            order_id: 1605,
            side: 1,
            price: 1001,
            qty: 0,
            ..resting
        };
        assert_ne!(apex_engine_submit_order(engine, &invalid_ask_quantity), 0);
        // Repeating an invalid ask quantity must not reserve the ID or
        // mutate the surviving bid before its corrected retry.
        assert_ne!(apex_engine_submit_order(engine, &invalid_ask_quantity), 0);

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
        // Cancelling an unknown ID while the bid is still live must not
        // change its observable sequence, price, quantity, or order count.
        assert_ne!(apex_engine_cancel_order(engine, resting.symbol_id, 1699), 0);
        let mut after_unknown_cancel = MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(
                engine,
                resting.symbol_id,
                after_unknown_cancel.as_mut_ptr()
            ),
            0
        );
        let after_unknown_cancel = after_unknown_cancel.assume_init();
        assert_eq!(after_unknown_cancel.sequence, before.sequence);
        assert_eq!(after_unknown_cancel.bid_count, before.bid_count);
        assert_eq!(after_unknown_cancel.ask_count, before.ask_count);
        assert_eq!(after_unknown_cancel.bids[0].price, before.bids[0].price);
        assert_eq!(after_unknown_cancel.bids[0].qty, before.bids[0].qty);
        assert_eq!(
            after_unknown_cancel.bids[0].order_count,
            before.bids[0].order_count
        );
        // Wrong-symbol cancellation must not remove the live bid or mutate
        // its observable L2 sequence, even when the order ID exists elsewhere.
        assert_ne!(
            apex_engine_cancel_order(engine, resting.symbol_id + 1, resting.order_id),
            0
        );
        let mut after_wrong_symbol = MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(
                engine,
                resting.symbol_id,
                after_wrong_symbol.as_mut_ptr()
            ),
            0
        );
        let after_wrong_symbol = after_wrong_symbol.assume_init();
        assert_eq!(after_wrong_symbol.sequence, before.sequence);
        assert_eq!(after_wrong_symbol.bid_count, before.bid_count);
        assert_eq!(after_wrong_symbol.ask_count, before.ask_count);
        assert_eq!(after_wrong_symbol.bids[0].price, before.bids[0].price);
        assert_eq!(after_wrong_symbol.bids[0].qty, before.bids[0].qty);
        assert_eq!(
            after_wrong_symbol.bids[0].order_count,
            before.bids[0].order_count
        );
        // Risk-rejected zero quantity must not consume its order ID either.
        // Retry with valid quantity on the same ID and confirm lifecycle cleanup.
        let corrected_quantity = ApexOrderC {
            qty: 3,
            price: 998,
            ..invalid
        };
        assert_eq!(apex_engine_submit_order(engine, &corrected_quantity), 0);
        assert_eq!(
            apex_engine_cancel_order(
                engine,
                corrected_quantity.symbol_id,
                corrected_quantity.order_id
            ),
            0
        );
        // Rejected submissions must not poison ID tracking: the corrected
        // order may reuse the rejected zero-price order ID.
        let corrected = ApexOrderC {
            price: 999,
            ..invalid_price
        };
        assert_eq!(apex_engine_submit_order(engine, &corrected), 0);
        assert_eq!(
            apex_engine_cancel_order(engine, corrected.symbol_id, corrected.order_id),
            0
        );
        // Retry the zero-quantity ask with a valid quantity and identical ID.
        let corrected_ask_quantity = ApexOrderC {
            qty: 2,
            ..invalid_ask_quantity
        };
        assert_eq!(apex_engine_submit_order(engine, &corrected_ask_quantity), 0);
        assert_eq!(
            apex_engine_cancel_order(
                engine,
                corrected_ask_quantity.symbol_id,
                corrected_ask_quantity.order_id
            ),
            0
        );
        // The rejected ask ID remains available for a valid non-crossing ask.
        let corrected_ask = ApexOrderC {
            price: 1001,
            ..invalid_ask
        };
        assert_eq!(apex_engine_submit_order(engine, &corrected_ask), 0);
        assert_eq!(
            apex_engine_cancel_order(engine, corrected_ask.symbol_id, corrected_ask.order_id),
            0
        );
        assert_eq!(
            apex_engine_cancel_order(engine, resting.symbol_id, resting.order_id),
            0
        );
        // All successfully retried orders and the original resting bid have
        // been cancelled. No rejected submission may leave ghost liquidity.
        let mut final_snapshot = MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(engine, resting.symbol_id, final_snapshot.as_mut_ptr()),
            0
        );
        let final_snapshot = final_snapshot.assume_init();
        assert_eq!(final_snapshot.bid_count, 0);
        assert_eq!(final_snapshot.ask_count, 0);
        // Cancelling an already-cancelled order must fail without creating
        // liquidity or advancing the observable book sequence.
        assert_ne!(
            apex_engine_cancel_order(engine, resting.symbol_id, resting.order_id),
            0
        );
        let mut after_duplicate_cancel = MaybeUninit::<ApexL2SnapshotC>::uninit();
        assert_eq!(
            apex_engine_get_l2_snapshot(
                engine,
                resting.symbol_id,
                after_duplicate_cancel.as_mut_ptr()
            ),
            0
        );
        let after_duplicate_cancel = after_duplicate_cancel.assume_init();
        assert_eq!(after_duplicate_cancel.sequence, final_snapshot.sequence);
        assert_eq!(after_duplicate_cancel.bid_count, 0);
        assert_eq!(after_duplicate_cancel.ask_count, 0);
        apex_engine_destroy(engine);
    }
}
