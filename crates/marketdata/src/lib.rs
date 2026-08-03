use nexus_core::Order;

pub struct ReplayEngine {
    pub tape: [Order; 3],
    pub cursor: usize,
}

impl ReplayEngine {
    pub fn new() -> Self {
        Self {
            tape: [
                Order { id: 1, symbol: 1, price: 50000, quantity: 10, timestamp_ns: 100, is_buy: false },
                Order { id: 2, symbol: 1, price: 49990, quantity: 15, timestamp_ns: 200, is_buy: false },
                Order { id: 3, symbol: 1, price: 50100, quantity: 5,  timestamp_ns: 300, is_buy: true },
            ],
            cursor: 0,
        }
    }

    #[inline(always)]
    pub fn next_event(&mut self) -> Option<Order> {
        if self.cursor >= self.tape.len() {
            None
        } else {
            let order = self.tape[self.cursor];
            self.cursor += 1;
            Some(order)
        }
    }
}
