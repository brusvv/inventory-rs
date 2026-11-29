//! Pure deterministic FIFO allocation and replay rules.
#![forbid(unsafe_code)]

use rust_decimal::Decimal;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CostLayer {
    pub id: String,
    pub sequence: u64,
    pub remaining_quantity: Decimal,
    pub unit_cost: Decimal,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Allocation {
    pub layer_id: String,
    pub quantity: Decimal,
    pub unit_cost: Decimal,
    pub extended_cost: Decimal,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum FifoError {
    #[error("requested quantity must be positive")]
    InvalidDemand,
    #[error("layer {0} contains a negative quantity or cost")]
    InvalidLayer(String),
    #[error("insufficient known/free FIFO quantity; remaining demand: {0}")]
    InsufficientStock(Decimal),
}

/// Allocates demand across already-eligible layers in stable FIFO sequence.
/// Persistence, locking, unknown-cost policy and replay activation belong to
/// application/infrastructure layers.
pub fn allocate(demand: Decimal, layers: &[CostLayer]) -> Result<Vec<Allocation>, FifoError> {
    if demand <= Decimal::ZERO {
        return Err(FifoError::InvalidDemand);
    }

    let mut ordered = layers.to_vec();
    for layer in &ordered {
        if layer.remaining_quantity < Decimal::ZERO || layer.unit_cost < Decimal::ZERO {
            return Err(FifoError::InvalidLayer(layer.id.clone()));
        }
    }
    ordered.sort_by_key(|layer| (layer.sequence, layer.id.clone()));

    let mut remaining = demand;
    let mut allocations = Vec::new();

    for layer in ordered {
        if remaining.is_zero() {
            break;
        }
        if layer.remaining_quantity.is_zero() {
            continue;
        }
        let quantity = remaining.min(layer.remaining_quantity);
        allocations.push(Allocation {
            layer_id: layer.id,
            quantity,
            unit_cost: layer.unit_cost,
            extended_cost: quantity * layer.unit_cost,
        });
        remaining -= quantity;
    }

    if !remaining.is_zero() {
        return Err(FifoError::InsufficientStock(remaining));
    }

    Ok(allocations)
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    fn layer(id: &str, sequence: u64, qty: i64, cost: i64) -> CostLayer {
        CostLayer {
            id: id.to_owned(),
            sequence,
            remaining_quantity: Decimal::from(qty),
            unit_cost: Decimal::from(cost),
        }
    }

    #[test]
    fn consumes_oldest_layer_first_and_spans_layers() {
        let allocations = allocate(
            Decimal::from(12),
            &[layer("b", 2, 10, 150), layer("a", 1, 10, 100)],
        )
        .expect("sufficient stock");

        assert_eq!(allocations.len(), 2);
        assert_eq!(allocations[0].layer_id, "a");
        assert_eq!(allocations[0].quantity, Decimal::from(10));
        assert_eq!(allocations[1].layer_id, "b");
        assert_eq!(allocations[1].quantity, Decimal::from(2));
        assert_eq!(
            allocations.iter().map(|a| a.extended_cost).sum::<Decimal>(),
            Decimal::from(1300)
        );
    }

    #[test]
    fn insufficient_stock_is_rejected() {
        let result = allocate(Decimal::from(2), &[layer("a", 1, 1, 10)]);
        assert_eq!(result, Err(FifoError::InsufficientStock(Decimal::ONE)));
    }
}
