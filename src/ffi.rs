//! Foreign Function Interface (FFI) exposing C ABI bindings for apex-match.

use crate::engine::matching_engine::MatchingEngine;
use crate::types::{Order, OrderType, STPMode, Side, TimeInForce};
use std::ffi::c_void;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[repr(C)]
pub struct ApexOrderC {
    pub order_id: u64,
    pub trader_id: u32,
    pub symbol_id: u32,
    pub side: u8,
    pub order_type: u8,
    pub tif: u8,
    pub stp_mode: u8,
    pub price: u64,
    pub qty: u64,
    pub timestamp_ns: u64,
}

#[repr(C)]
pub struct ApexL2LevelC {
    pub price: u64,
    pub qty: u64,
    pub order_count: u32,
}

#[repr(C)]
pub struct ApexL2SnapshotC {
    pub symbol_id: u32,
    pub sequence: u64,
    pub timestamp_ns: u64,
    pub bid_count: u32,
    pub ask_count: u32,
    pub bids: [ApexL2LevelC; 50],
    pub asks: [ApexL2LevelC; 50],
}

#[no_mangle]
pub extern "C" fn apex_engine_create(ring_buffer_capacity: usize) -> *mut c_void {
    // Never unwind across the C ABI; -3 denotes an internal panic for i32 APIs.
    // Bound untrusted C input before next_power_of_two and allocation. In
    // release (panic=abort), catch_unwind cannot recover from either a panic
    // or an allocation failure; reject pathological capacities up front.
    const MAX_FFI_RING_CAPACITY: usize = 1 << 20;
    if ring_buffer_capacity > MAX_FFI_RING_CAPACITY {
        return std::ptr::null_mut();
    }
    catch_unwind(AssertUnwindSafe(|| {
        let cap = if ring_buffer_capacity == 0 {
            65536
        } else {
            ring_buffer_capacity
        };
        let engine = Box::new(MatchingEngine::new(cap));
        Box::into_raw(engine) as *mut c_void
    }))
    .unwrap_or(std::ptr::null_mut())
}

/// # Safety
/// `engine_ptr` must be null or the exact live, uniquely owned handle returned by
/// `apex_engine_create`. A non-null handle must be destroyed exactly once and
/// must not be accessed concurrently, including by other FFI entry points.
#[no_mangle]
pub unsafe extern "C" fn apex_engine_destroy(engine_ptr: *mut c_void) {
    // Never unwind across the C ABI; -3 denotes an internal panic for i32 APIs.
    catch_unwind(AssertUnwindSafe(|| {
        if !engine_ptr.is_null() {
            let _ = Box::from_raw(engine_ptr as *mut MatchingEngine);
        }
    }))
    .unwrap_or(())
}

/// # Safety
/// `engine_ptr` must be a live handle returned by `apex_engine_create`, with
/// exclusive access for the entire call (no concurrent or reentrant access).
/// `order` must point to an initialized, properly aligned `ApexOrderC` that
/// remains readable for the call and does not alias the engine allocation.
/// Null pointers return -1; invalid non-null pointers are undefined behavior.
#[no_mangle]
pub unsafe extern "C" fn apex_engine_submit_order(
    engine_ptr: *mut c_void,
    order: *const ApexOrderC,
) -> i32 {
    // Never unwind across the C ABI; -3 denotes an internal panic for i32 APIs.
    catch_unwind(AssertUnwindSafe(|| {
        if engine_ptr.is_null() || order.is_null() {
            return -1;
        }
        // Validate the caller-owned order before borrowing the engine mutably.
        // Malformed discriminants must never enter the matching engine.
        let o = &*order;
        if o.side > 1 || o.order_type > 4 || o.tif > 3 || o.stp_mode > 3 {
            return -1;
        }
        let engine = &mut *(engine_ptr as *mut MatchingEngine);

        let side = match o.side {
            0 => Side::Buy,
            _ => Side::Sell,
        };
        let order_type = match o.order_type {
            0 => OrderType::Limit,
            1 => OrderType::Market,
            2 => OrderType::PostOnly,
            3 => OrderType::ImmediateOrCancel,
            4 => OrderType::FillOrKill,
            _ => OrderType::Limit,
        };
        let tif = match o.tif {
            0 => TimeInForce::GTC,
            1 => TimeInForce::IOC,
            2 => TimeInForce::FOK,
            _ => TimeInForce::Day,
        };
        let stp = match o.stp_mode {
            1 => STPMode::CancelOldest,
            2 => STPMode::CancelNewest,
            3 => STPMode::DecrementAndCancel,
            _ => STPMode::None,
        };

        let rust_order = Order::new(
            o.order_id,
            o.trader_id,
            o.symbol_id,
            side,
            order_type,
            tif,
            stp,
            o.price,
            o.qty,
            o.timestamp_ns,
        );

        match engine.submit_order_direct(rust_order) {
            Ok(_) => 0,
            Err(_) => -2,
        }
    }))
    .unwrap_or(-3)
}

/// # Safety
/// `engine_ptr` must be a live, correctly aligned handle from
/// `apex_engine_create`, exclusively accessible for this entire call.
/// Null returns -1; forged, dangling, or concurrently used handles are UB.
#[no_mangle]
pub unsafe extern "C" fn apex_engine_cancel_order(
    engine_ptr: *mut c_void,
    symbol_id: u32,
    order_id: u64,
) -> i32 {
    // Never unwind across the C ABI; -3 denotes an internal panic for i32 APIs.
    catch_unwind(AssertUnwindSafe(|| {
        if engine_ptr.is_null() {
            return -1;
        }
        let engine = &mut *(engine_ptr as *mut MatchingEngine);
        match engine.cancel_order_direct(symbol_id, order_id, 0) {
            Ok(_) => 0,
            Err(_) => -2,
        }
    }))
    .unwrap_or(-3)
}

/// # Safety
/// `engine_ptr` must be a live, correctly aligned handle from
/// `apex_engine_create`, exclusively accessible for this entire call.
/// Null returns -1; forged, dangling, or concurrently used handles are UB.
#[no_mangle]
pub unsafe extern "C" fn apex_engine_poll(engine_ptr: *mut c_void, max_events: usize) -> i32 {
    // Never unwind across the C ABI; -3 denotes an internal panic for i32 APIs.
    catch_unwind(AssertUnwindSafe(|| {
        if engine_ptr.is_null() {
            return -1;
        }
        let engine = &mut *(engine_ptr as *mut MatchingEngine);
        // C ABI returns i32: never wrap a large processed-event count negative.
        ffi_event_count(engine.poll_ring_buffer(max_events))
    }))
    .unwrap_or(-3)
}

fn ffi_event_count(count: usize) -> i32 {
    count.min(i32::MAX as usize) as i32
}

/// # Safety
/// `engine_ptr` must be a live handle from `apex_engine_create`, with no
/// concurrent or reentrant access for this call. `out_snapshot` must be a
/// properly aligned, writable storage for `ApexL2SnapshotC` for the full
/// call (initialization is not required), disjoint from the engine allocation
/// and all other live Rust objects.
/// Null returns -1; invalid non-null pointers or aliasing are UB.
#[no_mangle]
pub unsafe extern "C" fn apex_engine_get_l2_snapshot(
    engine_ptr: *mut c_void,
    symbol_id: u32,
    out_snapshot: *mut ApexL2SnapshotC,
) -> i32 {
    // Never unwind across the C ABI; -3 denotes an internal panic for i32 APIs.
    catch_unwind(AssertUnwindSafe(|| {
        if engine_ptr.is_null() || out_snapshot.is_null() {
            return -1;
        }
        let engine = &*(engine_ptr as *mut MatchingEngine);
        if let Some(snap) = engine.get_l2_snapshot(symbol_id, 50, 0) {
            // Build the entire result before publishing it. In particular, do not
            // create &mut to potentially uninitialized caller-owned C storage.
            let mut out = ApexL2SnapshotC {
                symbol_id: snap.symbol_id,
                sequence: snap.sequence,
                timestamp_ns: snap.timestamp_ns,
                bid_count: snap.bids.len().min(50) as u32,
                ask_count: snap.asks.len().min(50) as u32,
                bids: std::array::from_fn(|_| ApexL2LevelC {
                    price: 0,
                    qty: 0,
                    order_count: 0,
                }),
                asks: std::array::from_fn(|_| ApexL2LevelC {
                    price: 0,
                    qty: 0,
                    order_count: 0,
                }),
            };
            for (i, b) in snap.bids.iter().take(50).enumerate() {
                out.bids[i] = ApexL2LevelC {
                    price: b.price,
                    qty: b.qty,
                    order_count: b.order_count,
                };
            }
            for (i, a) in snap.asks.iter().take(50).enumerate() {
                out.asks[i] = ApexL2LevelC {
                    price: a.price,
                    qty: a.qty,
                    order_count: a.order_count,
                };
            }
            // ptr::write initializes output without reading its prior bytes.
            out_snapshot.write(out);
            0
        } else {
            -2
        }
    }))
    .unwrap_or(-3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ffi_l2_snapshot_caps_depth_at_fifty_levels() {
        let engine = apex_engine_create(128);
        assert!(!engine.is_null());
        let mut storage = std::mem::MaybeUninit::<ApexL2SnapshotC>::uninit();
        unsafe {
            for i in 0..51u64 {
                let mut order = valid_order();
                order.order_id = i + 1;
                order.price = 10_000 + i;
                assert_eq!(apex_engine_submit_order(engine, &order), 0);
            }
            assert_eq!(
                apex_engine_get_l2_snapshot(engine, 1, storage.as_mut_ptr()),
                0
            );
            let snapshot = storage.assume_init();
            assert_eq!(snapshot.bid_count, 50);
            assert_eq!(snapshot.ask_count, 0);
            assert_eq!(snapshot.bids[0].price, 10_050);
            assert_eq!(snapshot.bids[49].price, 10_001);
            assert!(snapshot
                .bids
                .iter()
                .all(|level| level.qty == 1 && level.order_count == 1));
            apex_engine_destroy(engine);
        }
    }

    #[test]
    fn ffi_event_count_saturates_without_wrapping_negative() {
        assert_eq!(ffi_event_count(0), 0);
        assert_eq!(ffi_event_count(1), 1);
        assert_eq!(ffi_event_count(i32::MAX as usize), i32::MAX);
        assert_eq!(ffi_event_count((i32::MAX as usize) + 1), i32::MAX);
        assert_eq!(ffi_event_count(usize::MAX), i32::MAX);
    }

    #[test]
    fn rust_ffi_layout_matches_public_c_header() {
        use std::mem::{align_of, offset_of, size_of};

        // C11/C++20 assertions in tests/abi_header_{c,cpp} independently
        // enforce the corresponding public header layout.
        assert_eq!(size_of::<ApexOrderC>(), 48);
        assert_eq!(align_of::<ApexOrderC>(), 8);
        assert_eq!(offset_of!(ApexOrderC, side), 16);
        assert_eq!(offset_of!(ApexOrderC, price), 24);
        assert_eq!(offset_of!(ApexOrderC, timestamp_ns), 40);

        assert_eq!(size_of::<ApexL2LevelC>(), 24);
        assert_eq!(offset_of!(ApexL2LevelC, order_count), 16);
        assert_eq!(size_of::<ApexL2SnapshotC>(), 2432);
        assert_eq!(offset_of!(ApexL2SnapshotC, bids), 32);
        assert_eq!(offset_of!(ApexL2SnapshotC, asks), 1232);
    }

    fn valid_order() -> ApexOrderC {
        ApexOrderC {
            order_id: 1,
            trader_id: 7,
            symbol_id: 1,
            side: 0,
            order_type: 0,
            tif: 0,
            stp_mode: 0,
            price: 10_000,
            qty: 1,
            timestamp_ns: 1,
        }
    }

    #[test]
    fn ffi_create_accepts_zero_as_documented_default_capacity() {
        // Zero is a supported request for the default capacity, not an
        // invalid handle or an attempt to create a zero-sized ring.
        let engine = apex_engine_create(0);
        assert!(!engine.is_null());
        let order = valid_order();
        unsafe {
            assert_eq!(apex_engine_submit_order(engine, &order), 0);
            assert_eq!(
                apex_engine_cancel_order(engine, order.symbol_id, order.order_id),
                0
            );
            apex_engine_destroy(engine);
        }
    }

    #[test]
    fn ffi_create_rejects_oversized_capacities_without_panicking() {
        assert!(apex_engine_create(usize::MAX).is_null());
        assert!(apex_engine_create((1 << 20) + 1).is_null());
        // An ordinary non-power-of-two capacity remains supported.
        let engine = apex_engine_create(17);
        assert!(!engine.is_null());
        unsafe { apex_engine_destroy(engine) };
    }

    #[test]
    fn ffi_rejects_null_pointers_without_dereferencing_them() {
        let order = valid_order();
        let mut snapshot = ApexL2SnapshotC {
            symbol_id: 0,
            sequence: 0,
            timestamp_ns: 0,
            bid_count: 0,
            ask_count: 0,
            bids: std::array::from_fn(|_| ApexL2LevelC {
                price: 0,
                qty: 0,
                order_count: 0,
            }),
            asks: std::array::from_fn(|_| ApexL2LevelC {
                price: 0,
                qty: 0,
                order_count: 0,
            }),
        };
        unsafe {
            assert_eq!(apex_engine_submit_order(std::ptr::null_mut(), &order), -1);
            assert_eq!(apex_engine_cancel_order(std::ptr::null_mut(), 1, 1), -1);
            assert_eq!(apex_engine_poll(std::ptr::null_mut(), 1), -1);
            assert_eq!(
                apex_engine_get_l2_snapshot(std::ptr::null_mut(), 1, &mut snapshot),
                -1
            );
            apex_engine_destroy(std::ptr::null_mut());
        }

        let engine = apex_engine_create(16);
        assert!(!engine.is_null());
        unsafe {
            assert_eq!(apex_engine_submit_order(engine, std::ptr::null()), -1);
            assert_eq!(
                apex_engine_get_l2_snapshot(engine, 1, std::ptr::null_mut()),
                -1
            );
            apex_engine_destroy(engine);
        }
    }

    #[test]
    fn ffi_snapshot_initializes_uninitialized_c_output_storage() {
        use std::mem::MaybeUninit;

        // The C ABI promises to initialize caller-owned output on success.
        // Constructing a Rust reference to uninitialized output would be UB;
        // pass the raw pointer and only assume initialization after success.
        let engine = apex_engine_create(16);
        assert!(!engine.is_null());
        let order = valid_order();
        let mut storage = MaybeUninit::<ApexL2SnapshotC>::uninit();
        unsafe {
            assert_eq!(apex_engine_submit_order(engine, &order), 0);
            assert_eq!(
                apex_engine_get_l2_snapshot(engine, order.symbol_id, storage.as_mut_ptr()),
                0
            );
            let snapshot = storage.assume_init();
            assert_eq!(snapshot.symbol_id, order.symbol_id);
            assert_eq!(snapshot.bid_count, 1);
            assert_eq!(snapshot.ask_count, 0);
            assert_eq!(snapshot.bids[0].price, order.price);
            assert_eq!(snapshot.bids[0].qty, order.qty);
            for level in &snapshot.bids[1..] {
                assert_eq!((level.price, level.qty, level.order_count), (0, 0, 0));
            }
            for level in &snapshot.asks {
                assert_eq!((level.price, level.qty, level.order_count), (0, 0, 0));
            }
            apex_engine_destroy(engine);
        }
    }

    #[test]
    fn ffi_snapshot_initializes_uninitialized_ask_output_storage() {
        use std::mem::MaybeUninit;

        let engine = apex_engine_create(16);
        assert!(!engine.is_null());
        let mut ask = valid_order();
        ask.side = 1;
        let mut storage = MaybeUninit::<ApexL2SnapshotC>::uninit();
        unsafe {
            assert_eq!(apex_engine_submit_order(engine, &ask), 0);
            assert_eq!(
                apex_engine_get_l2_snapshot(engine, ask.symbol_id, storage.as_mut_ptr()),
                0
            );
            let snapshot = storage.assume_init();
            assert_eq!(snapshot.symbol_id, ask.symbol_id);
            assert_eq!(snapshot.bid_count, 0);
            assert_eq!(snapshot.ask_count, 1);
            assert_eq!(snapshot.asks[0].price, ask.price);
            assert_eq!(snapshot.asks[0].qty, ask.qty);
            assert_eq!(snapshot.asks[0].order_count, 1);
            for level in &snapshot.asks[1..] {
                assert_eq!((level.price, level.qty, level.order_count), (0, 0, 0));
            }
            for level in &snapshot.bids {
                assert_eq!((level.price, level.qty, level.order_count), (0, 0, 0));
            }
            apex_engine_destroy(engine);
        }
    }

    #[test]
    fn ffi_snapshot_null_engine_preserves_caller_output() {
        let mut snapshot = ApexL2SnapshotC {
            symbol_id: 42,
            sequence: 99,
            timestamp_ns: 123,
            bid_count: 7,
            ask_count: 8,
            bids: std::array::from_fn(|_| ApexL2LevelC {
                price: 11,
                qty: 12,
                order_count: 13,
            }),
            asks: std::array::from_fn(|_| ApexL2LevelC {
                price: 21,
                qty: 22,
                order_count: 23,
            }),
        };
        let result = unsafe { apex_engine_get_l2_snapshot(std::ptr::null_mut(), 1, &mut snapshot) };
        assert_eq!(result, -1);
        assert_eq!(snapshot.symbol_id, 42);
        assert_eq!(snapshot.sequence, 99);
        assert_eq!(snapshot.timestamp_ns, 123);
        assert_eq!(snapshot.bid_count, 7);
        assert_eq!(snapshot.ask_count, 8);
        assert_eq!(snapshot.bids[0].price, 11);
        assert_eq!(snapshot.asks[49].order_count, 23);
    }

    #[test]
    fn ffi_missing_symbol_snapshot_preserves_caller_output() {
        let engine = apex_engine_create(16);
        assert!(!engine.is_null());
        let mut snapshot = ApexL2SnapshotC {
            symbol_id: 42,
            sequence: 99,
            timestamp_ns: 123,
            bid_count: 7,
            ask_count: 8,
            bids: std::array::from_fn(|_| ApexL2LevelC {
                price: 11,
                qty: 12,
                order_count: 13,
            }),
            asks: std::array::from_fn(|_| ApexL2LevelC {
                price: 21,
                qty: 22,
                order_count: 23,
            }),
        };
        unsafe {
            assert_eq!(apex_engine_get_l2_snapshot(engine, 999, &mut snapshot), -2);
            assert_eq!(snapshot.symbol_id, 42);
            assert_eq!(snapshot.sequence, 99);
            assert_eq!(snapshot.timestamp_ns, 123);
            assert_eq!(snapshot.bid_count, 7);
            assert_eq!(snapshot.ask_count, 8);
            for level in &snapshot.bids {
                assert_eq!((level.price, level.qty, level.order_count), (11, 12, 13));
            }
            for level in &snapshot.asks {
                assert_eq!((level.price, level.qty, level.order_count), (21, 22, 23));
            }
            apex_engine_destroy(engine);
        }
    }

    #[test]
    fn ffi_snapshot_clears_unused_levels_in_reused_c_buffer() {
        let engine = apex_engine_create(16);
        assert!(!engine.is_null());
        let order = valid_order();
        let mut snapshot = ApexL2SnapshotC {
            symbol_id: 99,
            sequence: 99,
            timestamp_ns: 99,
            bid_count: 50,
            ask_count: 50,
            bids: std::array::from_fn(|_| ApexL2LevelC {
                price: 999,
                qty: 999,
                order_count: 999,
            }),
            asks: std::array::from_fn(|_| ApexL2LevelC {
                price: 999,
                qty: 999,
                order_count: 999,
            }),
        };
        unsafe {
            assert_eq!(apex_engine_submit_order(engine, &order), 0);
            assert_eq!(
                apex_engine_get_l2_snapshot(engine, order.symbol_id, &mut snapshot),
                0
            );
            assert_eq!(snapshot.bid_count, 1);
            assert_eq!(snapshot.ask_count, 0);
            assert_eq!(snapshot.bids[0].price, order.price);
            for level in &snapshot.bids[1..] {
                assert_eq!((level.price, level.qty, level.order_count), (0, 0, 0));
            }
            for level in &snapshot.asks {
                assert_eq!((level.price, level.qty, level.order_count), (0, 0, 0));
            }

            // Reuse the same caller-owned buffer after removing the last bid.
            // A successful snapshot must clear the previously populated level.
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
            for level in &snapshot.bids {
                assert_eq!((level.price, level.qty, level.order_count), (0, 0, 0));
            }
            for level in &snapshot.asks {
                assert_eq!((level.price, level.qty, level.order_count), (0, 0, 0));
            }

            // Exercise the opposite side using the same caller-owned buffer.
            // Cancelling the final ask must clear its previously populated slot.
            let mut ask = valid_order();
            ask.order_id = 2;
            ask.side = 1;
            assert_eq!(apex_engine_submit_order(engine, &ask), 0);
            assert_eq!(
                apex_engine_get_l2_snapshot(engine, ask.symbol_id, &mut snapshot),
                0
            );
            assert_eq!(snapshot.bid_count, 0);
            assert_eq!(snapshot.ask_count, 1);
            assert_eq!(snapshot.asks[0].price, ask.price);
            assert_eq!(snapshot.asks[0].qty, ask.qty);
            assert_eq!(snapshot.asks[0].order_count, 1);
            assert_eq!(
                apex_engine_cancel_order(engine, ask.symbol_id, ask.order_id),
                0
            );
            assert_eq!(
                apex_engine_get_l2_snapshot(engine, ask.symbol_id, &mut snapshot),
                0
            );
            assert_eq!(snapshot.bid_count, 0);
            assert_eq!(snapshot.ask_count, 0);
            for level in &snapshot.bids {
                assert_eq!((level.price, level.qty, level.order_count), (0, 0, 0));
            }
            for level in &snapshot.asks {
                assert_eq!((level.price, level.qty, level.order_count), (0, 0, 0));
            }
            apex_engine_destroy(engine);
        }
    }

    #[test]
    fn ffi_rejected_order_does_not_poison_following_valid_submission() {
        let engine = apex_engine_create(16);
        assert!(!engine.is_null());
        let mut order = valid_order();
        order.order_type = u8::MAX;
        unsafe {
            assert_eq!(apex_engine_submit_order(engine, &order), -1);
            order.order_type = 0;
            assert_eq!(apex_engine_submit_order(engine, &order), 0);
            assert_eq!(
                apex_engine_cancel_order(engine, order.symbol_id, order.order_id),
                0
            );
            apex_engine_destroy(engine);
        }
    }

    #[test]
    fn ffi_rejects_every_invalid_discriminant_without_mutating_book() {
        let engine = apex_engine_create(16);
        assert!(!engine.is_null());
        let mut order = valid_order();
        // Check each C enum independently, including the first out-of-range
        // value and the maximum byte value.
        for invalid in [2_u8, u8::MAX] {
            order.side = invalid;
            unsafe {
                assert_eq!(apex_engine_submit_order(engine, &order), -1);
            }
            order.side = 0;
        }
        for invalid in [5_u8, u8::MAX] {
            order.order_type = invalid;
            unsafe {
                assert_eq!(apex_engine_submit_order(engine, &order), -1);
            }
            order.order_type = 0;
        }
        for invalid in [4_u8, u8::MAX] {
            order.tif = invalid;
            unsafe {
                assert_eq!(apex_engine_submit_order(engine, &order), -1);
            }
            order.tif = 0;
            order.stp_mode = invalid;
            unsafe {
                assert_eq!(apex_engine_submit_order(engine, &order), -1);
            }
            order.stp_mode = 0;
        }
        // No rejected submission may have inserted the order or consumed its ID.
        unsafe {
            assert_eq!(apex_engine_submit_order(engine, &order), 0);
            assert_eq!(
                apex_engine_cancel_order(engine, order.symbol_id, order.order_id),
                0
            );
            apex_engine_destroy(engine);
        }
    }

    #[test]
    fn ffi_cancel_missing_order_reports_failure_without_poisoning_engine() {
        let engine = apex_engine_create(16);
        assert!(!engine.is_null());
        let order = valid_order();
        unsafe {
            // A missing order is an engine-level rejection, not a pointer error.
            assert_eq!(
                apex_engine_cancel_order(engine, order.symbol_id, order.order_id),
                -2
            );
            // The rejected cancellation must not prevent the normal lifecycle.
            assert_eq!(apex_engine_submit_order(engine, &order), 0);
            assert_eq!(
                apex_engine_cancel_order(engine, order.symbol_id, order.order_id),
                0
            );
            assert_eq!(
                apex_engine_cancel_order(engine, order.symbol_id, order.order_id),
                -2
            );
            apex_engine_destroy(engine);
        }
    }

    #[test]
    fn ffi_create_submit_cancel_poll_smoke_test() {
        let engine = apex_engine_create(16);
        assert!(!engine.is_null());
        let order = valid_order();
        unsafe {
            assert_eq!(apex_engine_submit_order(engine, &order), 0);
            assert_eq!(
                apex_engine_cancel_order(engine, order.symbol_id, order.order_id),
                0
            );
            assert!(apex_engine_poll(engine, 16) >= 0);
            apex_engine_destroy(engine);
        }
    }

    #[test]
    fn poll_count_saturates_at_c_abi_limit() {
        assert_eq!(ffi_event_count(0), 0);
        assert_eq!(ffi_event_count(1), 1);
        assert_eq!(ffi_event_count(i32::MAX as usize), i32::MAX);
        assert_eq!(ffi_event_count(i32::MAX as usize + 1), i32::MAX);
        assert_eq!(ffi_event_count(usize::MAX), i32::MAX);
    }

    #[test]
    fn rejects_unknown_c_enum_values_without_processing_order() {
        let engine_ptr = apex_engine_create(16);
        let mut order = valid_order();

        // Exhaust the entire C u8 input space, not just the first invalid
        // discriminant. Every malformed value must fail before mutating state.
        for (field, first_invalid) in [(0, 2u8), (1, 5), (2, 4), (3, 4)] {
            for invalid_value in first_invalid..=u8::MAX {
                match field {
                    0 => order.side = invalid_value,
                    1 => order.order_type = invalid_value,
                    2 => order.tif = invalid_value,
                    3 => order.stp_mode = invalid_value,
                    _ => unreachable!(),
                }

                let result = unsafe { apex_engine_submit_order(engine_ptr, &order) };
                assert_eq!(
                    result, -1,
                    "field {field} value {invalid_value} should be rejected"
                );

                match field {
                    0 => order.side = 0,
                    1 => order.order_type = 0,
                    2 => order.tif = 0,
                    3 => order.stp_mode = 0,
                    _ => unreachable!(),
                }
            }
        }

        unsafe {
            let engine = &*(engine_ptr as *mut MatchingEngine);
            assert_eq!(engine.metrics.orders_processed, 0);
            apex_engine_destroy(engine_ptr);
        }
    }

    #[test]
    fn invalid_c_discriminants_preserve_existing_resting_order() {
        let engine = apex_engine_create(16);
        assert!(!engine.is_null());
        let resting = valid_order();
        let mut snapshot = ApexL2SnapshotC {
            symbol_id: 0,
            sequence: 0,
            timestamp_ns: 0,
            bid_count: 0,
            ask_count: 0,
            bids: std::array::from_fn(|_| ApexL2LevelC {
                price: 0,
                qty: 0,
                order_count: 0,
            }),
            asks: std::array::from_fn(|_| ApexL2LevelC {
                price: 0,
                qty: 0,
                order_count: 0,
            }),
        };

        unsafe {
            assert_eq!(apex_engine_submit_order(engine, &resting), 0);
            assert_eq!(
                apex_engine_get_l2_snapshot(engine, resting.symbol_id, &mut snapshot),
                0
            );
            let initial_sequence = snapshot.sequence;
            let initial_processed = (*(engine as *mut MatchingEngine)).metrics.orders_processed;

            for field in 0..4 {
                let mut invalid = valid_order();
                invalid.order_id = 100 + field;
                invalid.side = 1;
                match field {
                    0 => invalid.side = u8::MAX,
                    1 => invalid.order_type = u8::MAX,
                    2 => invalid.tif = u8::MAX,
                    3 => invalid.stp_mode = u8::MAX,
                    _ => unreachable!(),
                }
                assert_eq!(apex_engine_submit_order(engine, &invalid), -1);
                assert_eq!(
                    apex_engine_get_l2_snapshot(engine, resting.symbol_id, &mut snapshot),
                    0
                );
                assert_eq!(snapshot.sequence, initial_sequence);
                assert_eq!(snapshot.bid_count, 1);
                assert_eq!(snapshot.ask_count, 0);
                assert_eq!(snapshot.bids[0].price, resting.price);
                assert_eq!(snapshot.bids[0].qty, resting.qty);
                assert_eq!(snapshot.bids[0].order_count, 1);
                assert_eq!(
                    (*(engine as *mut MatchingEngine)).metrics.orders_processed,
                    initial_processed
                );
            }

            assert_eq!(
                apex_engine_cancel_order(engine, resting.symbol_id, resting.order_id),
                0
            );
            apex_engine_destroy(engine);
        }
    }

    #[test]
    fn ffi_snapshot_initializes_uninitialized_empty_book_output() {
        // A known symbol with no resting orders must still initialize every
        // caller-visible field; the caller must not need to zero the buffer.
        let engine = apex_engine_create(16);
        assert!(!engine.is_null());
        let order = valid_order();
        unsafe {
            assert_eq!(apex_engine_submit_order(engine, &order), 0);
            assert_eq!(
                apex_engine_cancel_order(engine, order.symbol_id, order.order_id),
                0
            );
            let mut output = std::mem::MaybeUninit::<ApexL2SnapshotC>::uninit();
            assert_eq!(
                apex_engine_get_l2_snapshot(engine, order.symbol_id, output.as_mut_ptr()),
                0
            );
            let snapshot = output.assume_init();
            assert_eq!(snapshot.symbol_id, order.symbol_id);
            assert_eq!(snapshot.bid_count, 0);
            assert_eq!(snapshot.ask_count, 0);
            for level in snapshot.bids.iter().chain(snapshot.asks.iter()) {
                assert_eq!((level.price, level.qty, level.order_count), (0, 0, 0));
            }
            apex_engine_destroy(engine);
        }
    }

    #[test]
    fn ffi_unknown_symbol_snapshot_preserves_caller_output() {
        // A failed lookup must not partially overwrite an existing C snapshot.
        let engine = apex_engine_create(16);
        assert!(!engine.is_null());
        let order = valid_order();
        unsafe {
            assert_eq!(apex_engine_submit_order(engine, &order), 0);
            let mut output = std::mem::MaybeUninit::<ApexL2SnapshotC>::uninit();
            assert_eq!(
                apex_engine_get_l2_snapshot(engine, order.symbol_id, output.as_mut_ptr()),
                0
            );
            let mut snapshot = output.assume_init();
            let original = (
                snapshot.symbol_id,
                snapshot.sequence,
                snapshot.timestamp_ns,
                snapshot.bid_count,
                snapshot.ask_count,
                snapshot.bids[0].price,
                snapshot.bids[0].qty,
                snapshot.bids[0].order_count,
            );
            assert_eq!(
                apex_engine_get_l2_snapshot(engine, order.symbol_id.wrapping_add(1), &mut snapshot),
                -2
            );
            assert_eq!(
                (
                    snapshot.symbol_id,
                    snapshot.sequence,
                    snapshot.timestamp_ns,
                    snapshot.bid_count,
                    snapshot.ask_count,
                    snapshot.bids[0].price,
                    snapshot.bids[0].qty,
                    snapshot.bids[0].order_count,
                ),
                original
            );
            assert_eq!(
                apex_engine_cancel_order(engine, order.symbol_id, order.order_id),
                0
            );
            apex_engine_destroy(engine);
        }
    }

    #[test]
    fn ffi_cancel_wrong_symbol_preserves_resting_order() {
        let engine = apex_engine_create(16);
        assert!(!engine.is_null());
        let order = valid_order();
        unsafe {
            assert_eq!(apex_engine_submit_order(engine, &order), 0);
            // Order IDs are scoped by symbol for cancellation. A request for
            // another symbol must not remove the resting order.
            assert_eq!(
                apex_engine_cancel_order(engine, order.symbol_id + 1, order.order_id),
                -2
            );
            assert_eq!(
                apex_engine_cancel_order(engine, order.symbol_id, order.order_id),
                0
            );
            assert_eq!(
                apex_engine_cancel_order(engine, order.symbol_id, order.order_id),
                -2
            );
            apex_engine_destroy(engine);
        }
    }

    #[test]
    fn ffi_null_snapshot_output_does_not_change_resting_book() {
        let engine = apex_engine_create(16);
        assert!(!engine.is_null());
        let order = valid_order();
        let mut snapshot = ApexL2SnapshotC {
            symbol_id: 0,
            sequence: 0,
            timestamp_ns: 0,
            bid_count: 0,
            ask_count: 0,
            bids: std::array::from_fn(|_| ApexL2LevelC {
                price: 0,
                qty: 0,
                order_count: 0,
            }),
            asks: std::array::from_fn(|_| ApexL2LevelC {
                price: 0,
                qty: 0,
                order_count: 0,
            }),
        };
        unsafe {
            assert_eq!(apex_engine_submit_order(engine, &order), 0);
            assert_eq!(
                apex_engine_get_l2_snapshot(engine, order.symbol_id, &mut snapshot),
                0
            );
            let before = snapshot.sequence;
            assert_eq!(
                apex_engine_get_l2_snapshot(engine, order.symbol_id, std::ptr::null_mut()),
                -1
            );
            assert_eq!(
                apex_engine_get_l2_snapshot(engine, order.symbol_id, &mut snapshot),
                0
            );
            assert_eq!(snapshot.sequence, before);
            assert_eq!(snapshot.bid_count, 1);
            assert_eq!(snapshot.ask_count, 0);
            assert_eq!(snapshot.bids[0].price, order.price);
            assert_eq!(snapshot.bids[0].qty, order.qty);
            assert_eq!(snapshot.bids[0].order_count, 1);
            assert_eq!(
                apex_engine_cancel_order(engine, order.symbol_id, order.order_id),
                0
            );
            apex_engine_destroy(engine);
        }
    }
    #[test]
    fn ffi_null_snapshot_output_does_not_poison_engine_or_remove_orders() {
        // Rejecting an invalid output pointer must not mutate a live book.
        // A subsequent valid snapshot and cancellation must still work.
        let engine = apex_engine_create(16);
        assert!(!engine.is_null());
        let order = valid_order();
        unsafe {
            assert_eq!(apex_engine_submit_order(engine, &order), 0);
            assert_eq!(
                apex_engine_get_l2_snapshot(engine, order.symbol_id, std::ptr::null_mut()),
                -1
            );
            let mut output = std::mem::MaybeUninit::<ApexL2SnapshotC>::uninit();
            assert_eq!(
                apex_engine_get_l2_snapshot(engine, order.symbol_id, output.as_mut_ptr()),
                0
            );
            let snapshot = output.assume_init();
            assert_eq!(snapshot.symbol_id, order.symbol_id);
            assert_eq!(snapshot.bid_count, 1);
            assert_eq!(snapshot.bids[0].price, order.price);
            assert_eq!(snapshot.bids[0].qty, order.qty);
            assert_eq!(
                apex_engine_cancel_order(engine, order.symbol_id, order.order_id),
                0
            );
            apex_engine_destroy(engine);
        }
    }

    #[test]
    fn ffi_rejected_capacity_does_not_prevent_subsequent_valid_engine() {
        // An invalid capacity must not poison subsequent independent handles.
        assert!(apex_engine_create((1 << 20) + 1).is_null());
        assert!(apex_engine_create(usize::MAX).is_null());

        let engine = apex_engine_create(16);
        assert!(!engine.is_null());
        let order = valid_order();
        unsafe {
            assert_eq!(apex_engine_submit_order(engine, &order), 0);
            let mut output = std::mem::MaybeUninit::<ApexL2SnapshotC>::uninit();
            assert_eq!(
                apex_engine_get_l2_snapshot(engine, order.symbol_id, output.as_mut_ptr()),
                0
            );
            let snapshot = output.assume_init();
            assert_eq!(snapshot.bid_count, 1);
            assert_eq!(snapshot.bids[0].price, order.price);
            assert_eq!(snapshot.bids[0].qty, order.qty);
            assert_eq!(
                apex_engine_cancel_order(engine, order.symbol_id, order.order_id),
                0
            );
            apex_engine_destroy(engine);
        }
    }
}
