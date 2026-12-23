use order_engine::{price_order, Order, PricingError};

fn assert_send_sync<T: Send + Sync>() {}

#[test]
fn public_types_preserve_send_and_sync() {
    assert_send_sync::<Order>();
    assert_send_sync::<PricingError>();
}

#[test]
fn prices_valid_order_with_discount() {
    let order = Order::new("widget-1", 4, 500);
    assert_eq!(order.sku(), "widget-1");
    assert_eq!(order.qty(), 4);
    assert_eq!(order.unit_cents(), 500);
    assert_eq!(price_order(&order, 1_000), Ok(1_800));
    assert_eq!(price_order(&order, 15_000), Ok(0));
}

#[test]
fn preserves_error_variants_and_messages() {
    let empty = Order::new("   ", 1, 100);
    assert_eq!(price_order(&empty, 0), Err(PricingError::EmptySku));
    assert_eq!(PricingError::EmptySku.to_string(), "sku cannot be empty");

    let zero = Order::new("widget-1", 0, 100);
    assert_eq!(price_order(&zero, 0), Err(PricingError::ZeroQuantity));

    let huge = Order::new("widget-1", 2, u64::MAX);
    assert_eq!(price_order(&huge, 0), Err(PricingError::Overflow));
}
