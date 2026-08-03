use nexus_core::Order;
use nexus_risk::RiskGuard;
use nexus_orderbook::OrderBook;
use nexus_marketdata::ReplayEngine;

#[test]
fn test_deterministic_replay_pipeline() {
    let mut book = OrderBook::new();
    let mut feed = ReplayEngine::new();
    let risk = RiskGuard::new(100_000_000, 100);

    book.asks[0] = Order { id: 99, symbol: 1, price: 50000, quantity: 10, timestamp_ns: 10, is_buy: false };
    book.ask_count = 1;

    let mut execution_count = 0;

    while let Some(mut inbound) = feed.next_event() {
        if risk.validate_order(inbound.price, inbound.quantity) {
            book.execute_matching(&mut inbound);
            execution_count += 1;
        }
    }

    assert_eq!(execution_count, 3, "Pipeline failed to ingest entire historical feed sequence.");
    assert_eq!(book.ask_count, 1, "Order book state did not resolve to deterministic bounds.");
    println!("[VERIFIED] System state matches expected baseline output exactly.");
}
