use nexus_core::{Price, Quantity};
use std::sync::atomic::{AtomicI64, Ordering};

pub struct RiskGuard {
    pub current_notional_exposure: AtomicI64,
    pub max_allowed_exposure: i64,
    pub max_order_size: Quantity,
}

impl RiskGuard {
    pub fn new(max_exposure: i64, max_qty: Quantity) -> Self {
        Self {
            current_notional_exposure: AtomicI64::new(0),
            max_allowed_exposure: max_exposure,
            max_order_size: max_qty,
        }
    }

    #[inline(always)]
    pub fn validate_order(&self, price: Price, qty: Quantity) -> bool {
        if qty <= 0 || qty > self.max_order_size || price <= 0 {
            return false;
        }
        
        let order_notional = match price.checked_mul(qty) {
            Some(val) => val,
            None => return false,
        };

        loop {
            let current = self.current_notional_exposure.load(Ordering::Acquire);
            let target_exposure = match current.checked_add(order_notional) {
                Some(val) => val,
                None => return false,
            };

            if target_exposure > self.max_allowed_exposure {
                return false;
            }

            if self.current_notional_exposure.compare_exchange_weak(
                current,
                target_exposure,
                Ordering::AcqRel,
                Ordering::Acquire
            ).is_ok() {
                return true;
            }
        }
    }
}
