use crate::model::{Order, PricingError};

pub(crate) fn validate_order(order: &Order) -> Result<(), PricingError> {
    if order.sku().trim().is_empty() {
        return Err(PricingError::EmptySku);
    }
    if order.qty() == 0 {
        return Err(PricingError::ZeroQuantity);
    }
    Ok(())
}
