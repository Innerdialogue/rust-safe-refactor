use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    sku: String,
    qty: u32,
    unit_cents: u64,
}

impl Order {
    pub fn new(sku: impl Into<String>, qty: u32, unit_cents: u64) -> Self {
        Self {
            sku: sku.into(),
            qty,
            unit_cents,
        }
    }

    pub fn sku(&self) -> &str {
        &self.sku
    }

    pub fn qty(&self) -> u32 {
        self.qty
    }

    pub fn unit_cents(&self) -> u64 {
        self.unit_cents
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PricingError {
    EmptySku,
    ZeroQuantity,
    Overflow,
}

impl fmt::Display for PricingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptySku => write!(f, "sku cannot be empty"),
            Self::ZeroQuantity => write!(f, "quantity must be at least 1"),
            Self::Overflow => write!(f, "order total overflowed u64"),
        }
    }
}

impl std::error::Error for PricingError {}
