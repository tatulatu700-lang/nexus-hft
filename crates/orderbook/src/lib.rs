use nexus_core::Order;

pub const MAX_BOOK_DEPTH: usize = 32;

pub struct OrderBook {
    pub bids: [Order; MAX_BOOK_DEPTH],
    pub asks: [Order; MAX_BOOK_DEPTH],
    pub bid_count: usize,
    pub ask_count: usize,
}

impl OrderBook {
    pub fn new() -> Self {
        Self {
            bids: [Order::default(); MAX_BOOK_DEPTH],
            asks: [Order::default(); MAX_BOOK_DEPTH],
            bid_count: 0,
            ask_count: 0,
        }
    }

    #[inline(always)]
    pub fn execute_matching(&mut self, incoming: &mut Order) {
        let targets = if incoming.is_buy { &mut self.asks } else { &mut self.bids };
        let count = if incoming.is_buy { &mut self.ask_count } else { &mut self.bid_count };
        let mut idx = 0;

        while idx < *count && incoming.quantity > 0 {
            let target = unsafe { targets.get_unchecked_mut(idx) };
            let price_matches = if incoming.is_buy {
                incoming.price >= target.price
            } else {
                incoming.price <= target.price
            };

            if price_matches {
                let match_qty = incoming.quantity.min(target.quantity);
                incoming.quantity -= match_qty;
                target.quantity -= match_qty;

                if target.quantity == 0 {
                    for k in idx..(*count - 1) {
                        targets[k] = targets[k + 1];
                    }
                    *count -= 1;
                    continue;
                }
            }
            idx += 1;
        }
    }
}
