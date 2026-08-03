pub type Price = i64;
pub type Quantity = i64;
pub type SymbolId = u32;

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
#[repr(C, align(64))]
pub struct Order {
    pub id: u64,
    pub symbol: SymbolId,
    pub price: Price,
    pub quantity: Quantity,
    pub timestamp_ns: u64,
    pub is_buy: bool,
}
