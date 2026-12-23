use crate::model::{Order, PricingError};
use crate::validation::validate_order;

pub fn price_order(order: &Order, discount_bps: u32) -> Result<u64, PricingError> {
    validate_order(order)?;
    let gross = order
        .unit_cents()
        .checked_mul(u64::from(order.qty()))
        .ok_or(PricingError::Overflow)?;
    let clamped_bps = discount_bps.min(10_000);
    let discount = (gross * u64::from(clamped_bps)) / 10_000;
    Ok(gross - discount)
}
