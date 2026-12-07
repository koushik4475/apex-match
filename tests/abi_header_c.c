#include "apex_match.h"
#include <stddef.h>
#include <stdint.h>

_Static_assert(sizeof(apex_order_t) == 48, "order ABI size");
_Static_assert(offsetof(apex_order_t, timestamp_ns) == 40, "order timestamp ABI");
_Static_assert(sizeof(apex_l2_level_t) == 24, "L2 level ABI");
_Static_assert(offsetof(apex_l2_snapshot_t, bids) == 32, "L2 bids ABI");
_Static_assert(offsetof(apex_l2_snapshot_t, asks) == 1232, "L2 asks ABI");

/* These public report types are not yet exported by a runtime C function.
 * Guard their documented native layout before any future FFI integration. */
_Static_assert(sizeof(apex_side_t) == 4, "fill side enum ABI");
_Static_assert(sizeof(apex_exec_status_t) == 4, "execution status enum ABI");
_Static_assert(sizeof(apex_fill_t) == 64, "fill ABI size");
_Static_assert(offsetof(apex_fill_t, maker_side) == 32, "fill side ABI");
_Static_assert(offsetof(apex_fill_t, price) == 40, "fill price ABI");
_Static_assert(offsetof(apex_fill_t, timestamp_ns) == 56, "fill timestamp ABI");
_Static_assert(sizeof(apex_execution_report_t) == 56, "report ABI size");
_Static_assert(offsetof(apex_execution_report_t, status) == 12, "report status ABI");
_Static_assert(offsetof(apex_execution_report_t, filled_qty) == 16, "report quantity ABI");
_Static_assert(offsetof(apex_execution_report_t, timestamp_ns) == 48, "report timestamp ABI");

int apex_abi_header_c(void) {
    apex_order_t order = {0};
    order.side = APEX_SIDE_BUY;
    order.order_type = APEX_ORDER_LIMIT;
    order.tif = APEX_TIF_GTC;
    order.stp_mode = APEX_STP_NONE;
    return (int)(order.side + order.order_type + order.tif + order.stp_mode);
}
