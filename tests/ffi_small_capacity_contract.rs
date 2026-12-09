//! Public C ABI constructor coverage for accepted small and default capacities.
//! Each handle is exclusively accessed and destroyed once.

use apex_match::ffi::{
    apex_engine_cancel_order, apex_engine_create, apex_engine_destroy, apex_engine_get_l2_snapshot,
    apex_engine_poll, apex_engine_submit_order, ApexL2SnapshotC, ApexOrderC,
};

#[test]
fn accepted_small_and_default_capacities_support_order_lifecycle() {
    // Zero requests the documented default. Odd capacities exercise internal
    // rounding without changing the externally visible ownership contract.
    for capacity in [0_usize, 1, 3, 17] {
        let engine = apex_engine_create(capacity);
        assert!(!engine.is_null(), "capacity {capacity} should be accepted");
        let order = ApexOrderC {
            order_id: 100 + capacity as u64,
            trader_id: 7,
            symbol_id: 42,
            side: 0,
            order_type: 0,
            tif: 0,
            stp_mode: 0,
            price: 100,
            qty: 2,
            timestamp_ns: 1,
        };
        unsafe {
            assert_eq!(
                apex_engine_submit_order(engine, &order),
                0,
                "capacity {capacity}"
            );
            // All accepted ring sizes must expose the same initialized L2 view.
            let mut snapshot: ApexL2SnapshotC = std::mem::zeroed();
            assert_eq!(
                apex_engine_get_l2_snapshot(engine, order.symbol_id, &mut snapshot),
                0
            );
            assert_eq!(snapshot.bid_count, 1);
            assert_eq!(snapshot.ask_count, 0);
            assert_eq!(snapshot.bids[0].price, order.price);
            assert_eq!(snapshot.bids[0].qty, order.qty);
            assert_eq!(
                apex_engine_cancel_order(engine, order.symbol_id, order.order_id),
                0
            );
            assert_eq!(
                apex_engine_get_l2_snapshot(engine, order.symbol_id, &mut snapshot),
                0
            );
            assert_eq!(snapshot.bid_count, 0);
            assert_eq!(snapshot.ask_count, 0);
            assert_eq!(snapshot.bids[0].qty, 0);
            assert_eq!(
                apex_engine_cancel_order(engine, order.symbol_id, order.order_id),
                -2
            );
            assert_eq!(apex_engine_poll(engine, 0), 0);
            apex_engine_destroy(engine);
        }
    }
}

#[test]
fn independent_handles_do_not_share_order_books() {
    let first = apex_engine_create(1);
    let second = apex_engine_create(3);
    assert!(!first.is_null());
    assert!(!second.is_null());
    assert_ne!(first, second);

    let order = ApexOrderC {
        order_id: 501,
        trader_id: 7,
        symbol_id: 42,
        side: 0,
        order_type: 0,
        tif: 0,
        stp_mode: 0,
        price: 100,
        qty: 2,
        timestamp_ns: 1,
    };
    unsafe {
        assert_eq!(apex_engine_submit_order(first, &order), 0);
        let mut first_book: ApexL2SnapshotC = std::mem::zeroed();
        assert_eq!(
            apex_engine_get_l2_snapshot(first, order.symbol_id, &mut first_book),
            0
        );
        assert_eq!(first_book.bid_count, 1);
        // The same order ID must be independently usable in another engine.
        assert_eq!(apex_engine_submit_order(second, &order), 0);
        assert_eq!(
            apex_engine_cancel_order(first, order.symbol_id, order.order_id),
            0
        );
        let mut second_book: ApexL2SnapshotC = std::mem::zeroed();
        assert_eq!(
            apex_engine_get_l2_snapshot(second, order.symbol_id, &mut second_book),
            0
        );
        assert_eq!(second_book.bid_count, 1);
        assert_eq!(second_book.bids[0].qty, order.qty);
        assert_eq!(
            apex_engine_cancel_order(second, order.symbol_id, order.order_id),
            0
        );
        apex_engine_destroy(first);
        apex_engine_destroy(second);
    }
}

#[test]
fn rejected_discriminants_preserve_small_capacity_engine_state() {
    // Invalid C enum tags must not mutate the book or prevent a later valid
    // submission, including when the ring has its minimum accepted capacity.
    for capacity in [1_usize, 3] {
        let engine = apex_engine_create(capacity);
        assert!(!engine.is_null());
        let mut order = ApexOrderC {
            order_id: 900,
            trader_id: 7,
            symbol_id: 42,
            side: 0,
            order_type: 0,
            tif: 0,
            stp_mode: 0,
            price: 100,
            qty: 2,
            timestamp_ns: 1,
        };
        unsafe {
            order.side = u8::MAX;
            assert_eq!(apex_engine_submit_order(engine, &order), -1);
            order.side = 0;
            order.order_type = u8::MAX;
            assert_eq!(apex_engine_submit_order(engine, &order), -1);
            order.order_type = 0;
            order.tif = u8::MAX;
            assert_eq!(apex_engine_submit_order(engine, &order), -1);
            order.tif = 0;
            order.stp_mode = u8::MAX;
            assert_eq!(apex_engine_submit_order(engine, &order), -1);
            order.stp_mode = 0;
            assert_eq!(apex_engine_submit_order(engine, &order), 0);
            let mut snapshot: ApexL2SnapshotC = std::mem::zeroed();
            assert_eq!(
                apex_engine_get_l2_snapshot(engine, order.symbol_id, &mut snapshot),
                0
            );
            assert_eq!(snapshot.bid_count, 1);
            assert_eq!(snapshot.bids[0].qty, order.qty);
            assert_eq!(
                apex_engine_cancel_order(engine, order.symbol_id, order.order_id),
                0
            );
            apex_engine_destroy(engine);
        }
    }
}
