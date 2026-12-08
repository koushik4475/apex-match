//! Public C ABI constructor coverage for accepted small and default capacities.
//! Each handle is exclusively accessed and destroyed once.

use apex_match::ffi::{
    apex_engine_cancel_order, apex_engine_create, apex_engine_destroy, apex_engine_poll,
    apex_engine_submit_order, ApexOrderC,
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
            assert_eq!(
                apex_engine_cancel_order(engine, order.symbol_id, order.order_id),
                0
            );
            assert_eq!(
                apex_engine_cancel_order(engine, order.symbol_id, order.order_id),
                -2
            );
            assert_eq!(apex_engine_poll(engine, 0), 0);
            apex_engine_destroy(engine);
        }
    }
}
