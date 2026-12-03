#include "apex_match.h"
#include <cstddef>
#include <cstdint>
#include <type_traits>

static_assert(std::is_standard_layout_v<apex_order_t>, "C++ ABI layout");
static_assert(sizeof(apex_order_t) == 48, "order ABI size");
static_assert(offsetof(apex_order_t, timestamp_ns) == 40, "order timestamp ABI");
static_assert(sizeof(apex_l2_level_t) == 24, "L2 level ABI");
static_assert(offsetof(apex_l2_snapshot_t, bids) == 32, "L2 bids ABI");
static_assert(offsetof(apex_l2_snapshot_t, asks) == 1232, "L2 asks ABI");

int apex_abi_header_cpp() {
    apex_order_t order{};
    order.side = APEX_SIDE_SELL;
    order.order_type = APEX_ORDER_FOK;
    order.tif = APEX_TIF_FOK;
    order.stp_mode = APEX_STP_CANCEL_NEWEST;
    return static_cast<int>(order.side + order.order_type + order.tif + order.stp_mode);
}
