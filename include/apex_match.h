/**
 * @file apex_match.h
 * @brief C API for apex-match: Ultra-Low-Latency HFT Matching Engine
 * @author koushik4475 <koushik4475@gmail.com>
 * @license MIT OR Apache-2.0
 */

#ifndef APEX_MATCH_H
#define APEX_MATCH_H

#include <stdint.h>
#include <stdbool.h>
#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef uint64_t apex_order_id_t;
typedef uint64_t apex_price_t;     /* Fixed point scaled price (e.g. 10000 = $1.0000) */
typedef uint64_t apex_qty_t;       /* Quantity in lots or base units */
typedef uint32_t apex_trader_id_t;
typedef uint32_t apex_symbol_id_t;

typedef enum {
    APEX_SIDE_BUY  = 0,
    APEX_SIDE_SELL = 1
} apex_side_t;

typedef enum {
    APEX_ORDER_LIMIT       = 0,
    APEX_ORDER_MARKET      = 1,
    APEX_ORDER_POST_ONLY   = 2,
    APEX_ORDER_IOC         = 3, /* Immediate Or Cancel */
    APEX_ORDER_FOK         = 4  /* Fill Or Kill */
} apex_order_type_t;

typedef enum {
    APEX_TIF_GTC = 0, /* Good 'Til Cancelled */
    APEX_TIF_IOC = 1, /* Immediate Or Cancel */
    APEX_TIF_FOK = 2, /* Fill Or Kill */
    APEX_TIF_DAY = 3  /* Good For Day */
} apex_tif_t;

typedef enum {
    APEX_STP_NONE                 = 0,
    APEX_STP_CANCEL_OLDEST        = 1,
    APEX_STP_CANCEL_NEWEST        = 2,
    APEX_STP_DECREMENT_AND_CANCEL = 3
} apex_stp_mode_t;

typedef enum {
    APEX_STATUS_ACCEPTED        = 0,
    APEX_STATUS_FILLED          = 1,
    APEX_STATUS_PARTIALLY_FILLED= 2,
    APEX_STATUS_CANCELLED       = 3,
    APEX_STATUS_REJECTED        = 4,
    APEX_STATUS_EXPIRED         = 5
} apex_exec_status_t;

typedef struct {
    apex_order_id_t   order_id;
    apex_trader_id_t  trader_id;
    apex_symbol_id_t  symbol_id;
    uint8_t           side;       /* APEX_SIDE_*; fixed-width C/Rust ABI */
    uint8_t           order_type; /* APEX_ORDER_* */
    uint8_t           tif;        /* APEX_TIF_* */
    uint8_t           stp_mode;   /* APEX_STP_* */
    apex_price_t      price;
    apex_qty_t        qty;
    uint64_t          timestamp_ns;
} apex_order_t;

/* Rust ApexOrderC uses four u8 discriminants. C enum storage is normally
 * int-sized and must not be embedded in this shared struct. Keep the public
 * enum constants for call-site readability while fixing the wire layout. */
#if defined(__cplusplus)
static_assert(sizeof(apex_order_t) == 48, "apex_order_t ABI size mismatch");
static_assert(offsetof(apex_order_t, side) == 16, "apex_order_t side offset mismatch");
static_assert(offsetof(apex_order_t, price) == 24, "apex_order_t price offset mismatch");
#elif defined(__STDC_VERSION__) && __STDC_VERSION__ >= 201112L
_Static_assert(sizeof(apex_order_t) == 48, "apex_order_t ABI size mismatch");
_Static_assert(offsetof(apex_order_t, side) == 16, "apex_order_t side offset mismatch");
_Static_assert(offsetof(apex_order_t, price) == 24, "apex_order_t price offset mismatch");
#endif

typedef struct {
    uint64_t          match_id;
    apex_order_id_t   maker_order_id;
    apex_order_id_t   taker_order_id;
    apex_trader_id_t  maker_trader_id;
    apex_trader_id_t  taker_trader_id;
    apex_side_t       maker_side;
    apex_price_t      price;
    apex_qty_t        qty;
    uint64_t          timestamp_ns;
} apex_fill_t;

typedef struct {
    apex_order_id_t    order_id;
    apex_trader_id_t   trader_id;
    apex_exec_status_t status;
    apex_qty_t         filled_qty;
    apex_qty_t         leaves_qty;
    apex_price_t       avg_price;
    uint32_t           error_code;
    uint64_t           timestamp_ns;
} apex_execution_report_t;

typedef struct {
    apex_price_t price;
    apex_qty_t   qty;
    uint32_t     order_count;
} apex_l2_level_t;

typedef struct {
    apex_symbol_id_t symbol_id;
    uint64_t         sequence;
    uint64_t         timestamp_ns;
    uint32_t         bid_count;
    uint32_t         ask_count;
    apex_l2_level_t  bids[50];
    apex_l2_level_t  asks[50];
} apex_l2_snapshot_t;

/* Public constructor limits (entry count, not bytes). Zero selects the default. */
#define APEX_DEFAULT_RING_BUFFER_CAPACITY ((size_t)65536)
#define APEX_MAX_RING_BUFFER_CAPACITY ((size_t)1048576)

/* Opaque pointer types */
typedef struct apex_engine_s apex_engine_t;

/* Matching Engine C Interface (paper trading only).
 * create: capacity 0 uses APEX_DEFAULT_RING_BUFFER_CAPACITY; capacities
 * greater than APEX_MAX_RING_BUFFER_CAPACITY return NULL without allocation.
 * Other positive capacities may be rounded up internally to a power of two.
 * Returns an owned handle on success; NULL may indicate a caught
 * Rust panic in unwind builds. Allocation failure is not guaranteed to
 * return NULL: Rust's default allocation-error handler aborts the process.
 * destroy: accepts NULL; other pointers must be live handles from create.
 * Integer functions: -1 = invalid/null input, -2 = engine operation failure
 * or unavailable snapshot, -3 = caught Rust panic (not recoverable).
 * poll: nonnegative processed count, saturated at INT32_MAX.
 * IMPORTANT: Cargo.toml sets [profile.release] panic = "abort". In release
 * builds a Rust panic aborts the entire process; catch_unwind cannot convert
 * it to -3 or NULL. The -3/NULL panic fallback only applies to builds using
 * panic = "unwind". Do not treat this API as crash-isolated in production.
 * After -3, stop using the affected engine; its internal state may be
 * inconsistent. Destroy the handle; do not attempt to resume trading.
 * A caught panic does not cover aborting panics, invalid non-NULL pointers,
 * concurrent use of a handle, or calling destroy twice.
 * Callers own handles until exactly one destroy; output pointers must be
 * valid, correctly aligned, initialized where read, and writable for the
 * full call. An order pointer must reference a live, initialized apex_order_t.
 * A snapshot output pointer may reference uninitialized writable storage for
 * apex_l2_snapshot_t; on success the entire structure is initialized, and
 * on failure its bytes are preserved. The pointer must reference distinct
 * properly aligned storage and must not overlap the engine allocation or
 * any other live Rust object.
 * A non-NULL engine pointer must be the exact unmodified handle returned by
 * create, and must not be used after destroy. Never call any function on the
 * same handle concurrently, including read-only snapshot calls: Rust obtains
 * exclusive references for mutations and assumes no overlapping access.
 * Passing forged, dangling, misaligned, overlapping or concurrently accessed
 * non-NULL pointers is undefined behavior, not a recoverable -1/-3 error.
 * The API is not thread-safe by contract; external serialization is required.
 */
apex_engine_t* apex_engine_create(size_t ring_buffer_capacity);
void           apex_engine_destroy(apex_engine_t* engine);

int32_t apex_engine_submit_order(apex_engine_t* engine, const apex_order_t* order);
int32_t apex_engine_cancel_order(apex_engine_t* engine, apex_symbol_id_t symbol_id, apex_order_id_t order_id);
int32_t apex_engine_poll(apex_engine_t* engine, size_t max_events);

int32_t apex_engine_get_l2_snapshot(apex_engine_t* engine, apex_symbol_id_t symbol_id, apex_l2_snapshot_t* out_snapshot);

#ifdef __cplusplus
}
#endif

#endif /* APEX_MATCH_H */
