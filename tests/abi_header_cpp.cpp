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

/* Pin native report layouts pending an actual Rust/C report interface. */
static_assert(std::is_standard_layout_v<apex_fill_t>, "fill standard layout");
static_assert(std::is_standard_layout_v<apex_execution_report_t>, "report standard layout");
static_assert(sizeof(apex_side_t) == 4, "fill side enum ABI");
static_assert(sizeof(apex_exec_status_t) == 4, "execution status enum ABI");
static_assert(sizeof(apex_fill_t) == 64, "fill ABI size");
static_assert(offsetof(apex_fill_t, maker_side) == 32, "fill side ABI");
static_assert(offsetof(apex_fill_t, price) == 40, "fill price ABI");
static_assert(offsetof(apex_fill_t, timestamp_ns) == 56, "fill timestamp ABI");
static_assert(sizeof(apex_execution_report_t) == 56, "report ABI size");
static_assert(offsetof(apex_execution_report_t, status) == 12, "report status ABI");
static_assert(offsetof(apex_execution_report_t, filled_qty) == 16, "report quantity ABI");
static_assert(offsetof(apex_execution_report_t, timestamp_ns) == 48, "report timestamp ABI");

int apex_abi_header_cpp() {
    apex_order_t order{};
    order.side = APEX_SIDE_SELL;
    order.order_type = APEX_ORDER_FOK;
    order.tif = APEX_TIF_FOK;
    order.stp_mode = APEX_STP_CANCEL_NEWEST;
    return static_cast<int>(order.side + order.order_type + order.tif + order.stp_mode);
}
