//! Comprehensive pre-trade risk validation engine.
//! Enforces price collars (fat-finger protection), rate limits, margin, and credit bounds.

use crate::risk::credit::CreditManager;
use crate::risk::margin::TraderAccount;
use crate::types::{Order, Price, RejectOrCancelReason, Side, SymbolId, TraderId};
use std::collections::HashMap;

/// Rate limiter state per trader using token bucket algorithm
#[derive(Debug, Clone)]
struct RateBucket {
    tokens: f64,
    capacity: f64,
    refill_rate_per_ns: f64,
    last_update_ns: u64,
}

impl RateBucket {
    fn new(capacity: f64, rate_per_second: f64) -> Self {
        Self {
            tokens: capacity,
            capacity,
            refill_rate_per_ns: rate_per_second / 1_000_000_000.0,
            last_update_ns: 0,
        }
    }

    fn try_consume(&mut self, timestamp_ns: u64) -> bool {
        if self.last_update_ns > 0 {
            let elapsed_ns = timestamp_ns.saturating_sub(self.last_update_ns);
            let added_tokens = (elapsed_ns as f64) * self.refill_rate_per_ns;
            self.tokens = (self.tokens + added_tokens).min(self.capacity);
        }
        self.last_update_ns = self.last_update_ns.max(timestamp_ns);

        if self.tokens >= 1.0 {
            self.tokens -= 1.0;
            true
        } else {
            false
        }
    }
}

/// Pre-trade risk validator
pub struct RiskValidator {
    pub accounts: HashMap<TraderId, TraderAccount>,
    pub credit_manager: CreditManager,
    pub price_collar_pct: f64, // E.g. 0.05 for +/- 5%
    pub reference_prices: HashMap<SymbolId, Price>,
    rate_limiters: HashMap<TraderId, RateBucket>,
    rate_limit_capacity: f64,
    rate_limit_per_second: f64,
}

impl Default for RiskValidator {
    fn default() -> Self {
        Self::new(0.05, 50_000.0) // 5% collar, 50k orders/sec
    }
}

impl RiskValidator {
    pub fn new(price_collar_pct: f64, max_orders_per_sec: f64) -> Self {
        Self::with_rate_limit(price_collar_pct, max_orders_per_sec, max_orders_per_sec)
    }

    /// Configure burst capacity independently from the sustained refill rate.
    pub fn with_rate_limit(price_collar_pct: f64, capacity: f64, rate_per_second: f64) -> Self {
        Self {
            accounts: HashMap::new(),
            credit_manager: CreditManager::new(),
            price_collar_pct,
            reference_prices: HashMap::new(),
            rate_limiters: HashMap::new(),
            rate_limit_capacity: capacity,
            rate_limit_per_second: rate_per_second,
        }
    }

    pub fn set_reference_price(&mut self, symbol_id: SymbolId, price: Price) {
        self.reference_prices.insert(symbol_id, price);
    }

    pub fn add_account(&mut self, account: TraderAccount) {
        self.accounts.insert(account.trader_id, account);
    }

    /// Primary pre-trade validation gate
    pub fn validate_order(&mut self, order: &Order) -> Result<(), RejectOrCancelReason> {
        // 1. Basic sanity checks
        if order.original_qty == 0 {
            return Err(RejectOrCancelReason::InvalidQuantity);
        }
        if order.price == 0 && order.order_type != crate::types::OrderType::Market {
            return Err(RejectOrCancelReason::InvalidPrice);
        }

        // 2. High-frequency rate limiting (token bucket)
        let rate_limiter = self
            .rate_limiters
            .entry(order.trader_id)
            .or_insert_with(|| {
                RateBucket::new(self.rate_limit_capacity, self.rate_limit_per_second)
            });

        if !rate_limiter.try_consume(order.timestamp_ns) {
            return Err(RejectOrCancelReason::RateLimitThrottled);
        }

        // 3. Price Collar (Fat-Finger Protection)
        if let Some(&ref_price) = self.reference_prices.get(&order.symbol_id) {
            if ref_price > 0 && order.order_type != crate::types::OrderType::Market {
                let max_price = ((ref_price as f64) * (1.0 + self.price_collar_pct)) as Price;
                let min_price = ((ref_price as f64) * (1.0 - self.price_collar_pct)) as Price;

                match order.side {
                    Side::Buy => {
                        if order.price > max_price {
                            return Err(RejectOrCancelReason::PriceCollarViolation);
                        }
                    }
                    Side::Sell => {
                        if order.price < min_price {
                            return Err(RejectOrCancelReason::PriceCollarViolation);
                        }
                    }
                }
            }
        }

        // Market orders commonly carry price=0. Never let that zero bypass
        // notional/turnover and margin limits. Require a positive reference
        // price for pre-trade estimates; settlement still uses actual fills.
        let mut priced_market_order;
        let risk_order = if order.order_type == crate::types::OrderType::Market {
            let reference_price = self
                .reference_prices
                .get(&order.symbol_id)
                .copied()
                .filter(|&price| price > 0)
                .ok_or(RejectOrCancelReason::InvalidPrice)?;
            priced_market_order = order.clone();
            priced_market_order.price = reference_price;
            &priced_market_order
        } else {
            order
        };

        // 4. Credit & Turnover validation
        self.credit_manager.validate(risk_order)?;

        // 5. Margin validation (if account registered)
        if let Some(account) = self.accounts.get(&order.trader_id) {
            account.validate_order_margin(risk_order)?;
        }

        Ok(())
    }

    pub fn record_order_placed(&mut self, trader_id: TraderId) {
        self.credit_manager.on_order_placed(trader_id);
    }

    pub fn record_order_closed(&mut self, trader_id: TraderId) {
        self.credit_manager.on_order_closed(trader_id);
    }
}

#[cfg(test)]
mod market_order_risk_tests {
    use super::*;
    use crate::risk::credit::TraderRiskLimits;
    use crate::types::{OrderType, STPMode, TimeInForce};

    fn market_order() -> Order {
        Order::new(
            1,
            7,
            42,
            Side::Buy,
            OrderType::Market,
            TimeInForce::IOC,
            STPMode::None,
            0,
            10,
            1,
        )
    }

    #[test]
    fn market_order_requires_reference_price_for_risk() {
        let mut validator = RiskValidator::default();
        assert_eq!(
            validator.validate_order(&market_order()),
            Err(RejectOrCancelReason::InvalidPrice)
        );
        validator.set_reference_price(42, 0);
        assert_eq!(
            validator.validate_order(&market_order()),
            Err(RejectOrCancelReason::InvalidPrice)
        );
    }

    #[test]
    fn market_order_uses_reference_price_for_credit_notional() {
        let mut validator = RiskValidator::default();
        validator.set_reference_price(42, 100);
        validator
            .credit_manager
            .register(TraderRiskLimits::new(7, 100, 999, 10_000, 10));
        assert_eq!(
            validator.validate_order(&market_order()),
            Err(RejectOrCancelReason::RiskLimitExceeded)
        );
    }

    #[test]
    fn market_order_uses_reference_price_for_margin() {
        let mut validator = RiskValidator::default();
        validator.set_reference_price(42, 100);
        validator.add_account(TraderAccount::new(7, 99, 0.1, 0.05));
        assert_eq!(
            validator.validate_order(&market_order()),
            Err(RejectOrCancelReason::InsufficientMargin)
        );
    }
}
