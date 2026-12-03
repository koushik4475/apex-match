#include "apex_match.h"
#include <stddef.h>
#include <stdint.h>

_Static_assert(sizeof(apex_order_t) == 48, "order ABI size");
_Static_assert(offsetof(apex_order_t, timestamp_ns) == 40, "order timestamp ABI");
_Static_assert(sizeof(apex_l2_level_t) == 24, "L2 level ABI");
_Static_assert(offsetof(apex_l2_snapshot_t, bids) == 32, "L2 bids ABI");
_Static_assert(offsetof(apex_l2_snapshot_t, asks) == 1232, "L2 asks ABI");

int apex_abi_header_c(void) {
    apex_order_t order = {0};
    order.side = APEX_SIDE_BUY;
    order.order_type = APEX_ORDER_LIMIT;
    order.tif = APEX_TIF_GTC;
    order.stp_mode = APEX_STP_NONE;
    return (int)(order.side + order.order_type + order.tif + order.stp_mode);
}
