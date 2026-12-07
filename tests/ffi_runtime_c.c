/* Linked C-to-Rust smoke test: exercises the actual exported cdylib ABI. */
#include "apex_match.h"
#include <assert.h>
/* The smoke test uses assert() for every ABI check. Never silently compile
 * it out when a build system injects NDEBUG (for example Release CMake). */
#ifdef NDEBUG
#error "ffi_runtime_c requires assertions enabled; remove NDEBUG from test flags"
#endif
#include <stdint.h>

int main(void) {
    apex_order_t order = {0};
    order.order_id = 101;
    order.trader_id = 7;
    order.symbol_id = 1;
    order.side = APEX_SIDE_BUY;
    order.order_type = APEX_ORDER_LIMIT;
    order.tif = APEX_TIF_GTC;
    order.stp_mode = APEX_STP_NONE;
    order.price = 10000;
    order.qty = 1;
    order.timestamp_ns = 1;

    assert(apex_engine_submit_order(NULL, &order) == -1);
    assert(apex_engine_cancel_order(NULL, 1, 101) == -1);
    assert(apex_engine_poll(NULL, 1) == -1);
    apex_l2_snapshot_t snapshot = {0};
    assert(apex_engine_get_l2_snapshot(NULL, 1, &snapshot) == -1);
    apex_engine_destroy(NULL);

    /* Malicious C capacities must fail before power-of-two rounding or
     * attempting an unbounded allocation in panic=abort release builds. */
    assert(apex_engine_create(SIZE_MAX) == NULL);
    assert(apex_engine_create(APEX_MAX_RING_BUFFER_CAPACITY + 1) == NULL);
    assert(APEX_DEFAULT_RING_BUFFER_CAPACITY == (size_t)65536);
    assert(APEX_MAX_RING_BUFFER_CAPACITY == (size_t)1048576);

    apex_engine_t *engine = apex_engine_create(16);
    assert(engine != NULL);
    assert(apex_engine_submit_order(engine, NULL) == -1);
    /* A missing cancellation must report an engine rejection without
     * preventing a subsequent valid native C order lifecycle. */
    assert(apex_engine_cancel_order(engine, order.symbol_id, order.order_id) == -2);
    assert(apex_engine_get_l2_snapshot(engine, 1, NULL) == -1);

    /* A failed lookup must preserve every byte of the caller-owned C output.
     * Test through the linked shared library, not only Rust's FFI unit tests. */
    apex_l2_snapshot_t missing = {0};
    missing.symbol_id = 42;
    missing.sequence = 99;
    missing.timestamp_ns = 123;
    missing.bid_count = 7;
    missing.ask_count = 8;
    for (size_t i = 0; i < 50; ++i) {
        missing.bids[i].price = 11;
        missing.bids[i].qty = 12;
        missing.bids[i].order_count = 13;
        missing.asks[i].price = 21;
        missing.asks[i].qty = 22;
        missing.asks[i].order_count = 23;
    }
    assert(apex_engine_get_l2_snapshot(engine, 999, &missing) == -2);
    assert(missing.symbol_id == 42);
    assert(missing.sequence == 99);
    assert(missing.timestamp_ns == 123);
    assert(missing.bid_count == 7);
    assert(missing.ask_count == 8);
    for (size_t i = 0; i < 50; ++i) {
        assert(missing.bids[i].price == 11);
        assert(missing.bids[i].qty == 12);
        assert(missing.bids[i].order_count == 13);
        assert(missing.asks[i].price == 21);
        assert(missing.asks[i].qty == 22);
        assert(missing.asks[i].order_count == 23);
    }

    /* Invalid discriminants from native C must not be coerced into orders.
     * Restore each field before testing the next one. */
    order.side = 2; /* first value outside the valid side range */
    assert(apex_engine_submit_order(engine, &order) == -1);
    order.side = UINT8_MAX;
    assert(apex_engine_submit_order(engine, &order) == -1);
    order.side = APEX_SIDE_BUY;

    order.order_type = 5; /* first value outside the valid type range */
    assert(apex_engine_submit_order(engine, &order) == -1);
    order.order_type = UINT8_MAX;
    assert(apex_engine_submit_order(engine, &order) == -1);
    order.order_type = APEX_ORDER_LIMIT;

    order.tif = 4; /* first value outside the valid TIF range */
    assert(apex_engine_submit_order(engine, &order) == -1);
    order.tif = UINT8_MAX;
    assert(apex_engine_submit_order(engine, &order) == -1);
    order.tif = APEX_TIF_GTC;

    order.stp_mode = 4; /* first value outside the valid STP range */
    assert(apex_engine_submit_order(engine, &order) == -1);
    order.stp_mode = UINT8_MAX;
    assert(apex_engine_submit_order(engine, &order) == -1);
    order.stp_mode = APEX_STP_NONE;
    assert(apex_engine_submit_order(engine, &order) == 0);
    /* Reuse one native C snapshot buffer across both sides and cancellations.
     * A successful snapshot must clear all slots beyond the reported counts. */
    apex_l2_snapshot_t reused = {0};
    for (size_t i = 0; i < 50; ++i) {
        reused.bids[i].price = 999;
        reused.bids[i].qty = 999;
        reused.bids[i].order_count = 999;
        reused.asks[i].price = 999;
        reused.asks[i].qty = 999;
        reused.asks[i].order_count = 999;
    }
    assert(apex_engine_get_l2_snapshot(engine, order.symbol_id, &reused) == 0);
    assert(reused.bid_count == 1);
    assert(reused.ask_count == 0);
    assert(reused.bids[0].price == order.price);
    assert(reused.bids[0].qty == order.qty);
    assert(reused.symbol_id == order.symbol_id);
    assert(reused.bids[0].order_count == 1);
    /* A wrong-symbol cancellation must not delete this resting bid.
     * Verify via the linked native ABI and a fresh L2 read. */
    assert(apex_engine_cancel_order(engine, order.symbol_id + 1, order.order_id) == -2);
    assert(apex_engine_get_l2_snapshot(engine, order.symbol_id, &reused) == 0);
    assert(reused.bid_count == 1);
    assert(reused.bids[0].price == order.price);
    assert(reused.bids[0].qty == order.qty);
    assert(reused.bids[0].order_count == 1);
    for (size_t i = 1; i < 50; ++i) {
        assert(reused.bids[i].price == 0);
        assert(reused.bids[i].qty == 0);
        assert(reused.bids[i].order_count == 0);
    }
    for (size_t i = 0; i < 50; ++i) {
        assert(reused.asks[i].price == 0);
        assert(reused.asks[i].qty == 0);
        assert(reused.asks[i].order_count == 0);
    }
    assert(apex_engine_cancel_order(engine, order.symbol_id, order.order_id) == 0);
    assert(apex_engine_get_l2_snapshot(engine, order.symbol_id, &reused) == 0);
    assert(reused.bid_count == 0);
    assert(reused.ask_count == 0);
    assert(reused.symbol_id == order.symbol_id);
    for (size_t i = 0; i < 50; ++i) {
        assert(reused.bids[i].price == 0);
        assert(reused.bids[i].qty == 0);
        assert(reused.bids[i].order_count == 0);
    }

    order.order_id = 102;
    order.side = APEX_SIDE_SELL;
    assert(apex_engine_submit_order(engine, &order) == 0);
    assert(apex_engine_get_l2_snapshot(engine, order.symbol_id, &reused) == 0);
    assert(reused.bid_count == 0);
    assert(reused.ask_count == 1);
    assert(reused.asks[0].price == order.price);
    assert(reused.asks[0].qty == order.qty);
    assert(reused.symbol_id == order.symbol_id);
    assert(reused.asks[0].order_count == 1);
    assert(apex_engine_cancel_order(engine, order.symbol_id, order.order_id) == 0);
    assert(apex_engine_get_l2_snapshot(engine, order.symbol_id, &reused) == 0);
    assert(reused.bid_count == 0);
    assert(reused.ask_count == 0);
    for (size_t i = 0; i < 50; ++i) {
        assert(reused.bids[i].price == 0);
        assert(reused.bids[i].qty == 0);
        assert(reused.bids[i].order_count == 0);
        assert(reused.asks[i].price == 0);
        assert(reused.asks[i].qty == 0);
        assert(reused.asks[i].order_count == 0);
    }
    /* Aggregated same-price liquidity must expose a live resting-order count,
     * not a stale count after one of two orders is cancelled. */
    order.side = APEX_SIDE_BUY;
    order.order_id = 103;
    assert(apex_engine_submit_order(engine, &order) == 0);
    order.order_id = 104;
    assert(apex_engine_submit_order(engine, &order) == 0);
    assert(apex_engine_get_l2_snapshot(engine, order.symbol_id, &reused) == 0);
    assert(reused.bid_count == 1);
    assert(reused.bids[0].order_count == 2);
    assert(reused.bids[0].qty == order.qty * 2);
    assert(apex_engine_cancel_order(engine, order.symbol_id, 103) == 0);
    assert(apex_engine_get_l2_snapshot(engine, order.symbol_id, &reused) == 0);
    assert(reused.bid_count == 1);
    assert(reused.bids[0].order_count == 1);
    assert(reused.bids[0].qty == order.qty);
    assert(apex_engine_cancel_order(engine, order.symbol_id, 104) == 0);
    assert(apex_engine_get_l2_snapshot(engine, order.symbol_id, &reused) == 0);
    assert(reused.bid_count == 0);
    assert(reused.bids[0].order_count == 0);
    assert(reused.bids[0].qty == 0);
    /* Verify ask-side aggregation independently: a partial cancellation
     * must not leave stale counts or quantities in the reused C buffer. */
    order.side = APEX_SIDE_SELL;
    order.order_id = 105;
    assert(apex_engine_submit_order(engine, &order) == 0);
    order.order_id = 106;
    assert(apex_engine_submit_order(engine, &order) == 0);
    assert(apex_engine_get_l2_snapshot(engine, order.symbol_id, &reused) == 0);
    assert(reused.bid_count == 0);
    assert(reused.ask_count == 1);
    assert(reused.asks[0].price == order.price);
    assert(reused.asks[0].order_count == 2);
    assert(reused.asks[0].qty == order.qty * 2);
    assert(apex_engine_cancel_order(engine, order.symbol_id, 105) == 0);
    assert(apex_engine_get_l2_snapshot(engine, order.symbol_id, &reused) == 0);
    assert(reused.ask_count == 1);
    assert(reused.asks[0].order_count == 1);
    assert(reused.asks[0].qty == order.qty);
    assert(apex_engine_cancel_order(engine, order.symbol_id, 106) == 0);
    assert(apex_engine_get_l2_snapshot(engine, order.symbol_id, &reused) == 0);
    assert(reused.ask_count == 0);
    assert(reused.asks[0].order_count == 0);
    assert(reused.asks[0].qty == 0);
    assert(apex_engine_poll(engine, 16) >= 0);
    apex_engine_destroy(engine);

    /* Independent engine handles must not share order state. The documented
     * zero-capacity constructor uses the default ring-buffer capacity. */
    apex_engine_t *first = apex_engine_create(0);
    apex_engine_t *second = apex_engine_create(16);
    assert(first != NULL);
    assert(second != NULL);
    assert(first != second);

    /* The independent-engine assertions below inspect bid liquidity. Restore
     * the buy side after the preceding ask-side aggregation regression. */
    order.side = APEX_SIDE_BUY;
    order.order_id = 202;
    assert(apex_engine_submit_order(first, &order) == 0);
    assert(apex_engine_submit_order(second, &order) == 0);
    /* Both books must independently contain the order before either cancel. */
    apex_l2_snapshot_t first_book = {0};
    apex_l2_snapshot_t second_book = {0};
    assert(apex_engine_get_l2_snapshot(first, order.symbol_id, &first_book) == 0);
    assert(apex_engine_get_l2_snapshot(second, order.symbol_id, &second_book) == 0);
    assert(first_book.bid_count == 1);
    assert(second_book.bid_count == 1);
    assert(first_book.bids[0].price == order.price);
    assert(first_book.bids[0].qty == order.qty);
    assert(second_book.bids[0].price == order.price);
    assert(second_book.bids[0].qty == order.qty);
    assert(apex_engine_cancel_order(first, order.symbol_id, order.order_id) == 0);
    /* Cancelling in the first engine must leave the second engine's
     * resting bid untouched, even when both use the same order ID. */
    assert(apex_engine_get_l2_snapshot(first, order.symbol_id, &first_book) == 0);
    assert(apex_engine_get_l2_snapshot(second, order.symbol_id, &second_book) == 0);
    assert(first_book.bid_count == 0);
    assert(second_book.bid_count == 1);
    assert(second_book.bids[0].price == order.price);
    assert(second_book.bids[0].qty == order.qty);
    assert(apex_engine_cancel_order(first, order.symbol_id, order.order_id) == -2);
    assert(apex_engine_cancel_order(second, order.symbol_id, order.order_id) == 0);
    /* The second cancellation must also remove its resting liquidity,
     * without resurrecting any order in the first engine. */
    assert(apex_engine_get_l2_snapshot(first, order.symbol_id, &first_book) == 0);
    assert(apex_engine_get_l2_snapshot(second, order.symbol_id, &second_book) == 0);
    assert(first_book.bid_count == 0);
    assert(second_book.bid_count == 0);
    assert(apex_engine_cancel_order(second, order.symbol_id, order.order_id) == -2);
    assert(apex_engine_poll(first, 16) >= 0);
    assert(apex_engine_poll(second, 16) >= 0);

    /* Destroying one engine must not invalidate the other handle. */
    apex_engine_destroy(first);
    order.order_id = 203;
    order.timestamp_ns += 1;
    assert(apex_engine_submit_order(second, &order) == 0);
    assert(apex_engine_get_l2_snapshot(second, order.symbol_id, &second_book) == 0);
    assert(second_book.bid_count == 1);
    assert(second_book.bids[0].qty == order.qty);
    assert(apex_engine_cancel_order(second, order.symbol_id, order.order_id) == 0);
    assert(apex_engine_get_l2_snapshot(second, order.symbol_id, &second_book) == 0);
    assert(second_book.bid_count == 0);
    apex_engine_destroy(second);
    return 0;
}
