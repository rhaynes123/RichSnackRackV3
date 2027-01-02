use laravel::errors::Status;
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

use crate::models::OrderStatus;

/// Something that happened to an order. Stored entries are never changed, so a new shape needs a
/// new variant.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum OrderEvent {
    Created {
        customer_id: Uuid,
    },
    ItemAdded {
        product_id: Uuid,
        product_name: String,
        price: Decimal,
        quantity: i32,
    },
    Submitted,
    Cancelled {
        reason: CancelReason,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CancelReason {
    Requested,
    Expired,
}

/// Why an order can't do what was asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error, Status)]
pub enum OrderError {
    #[error("Order not found.")]
    #[status(404)]
    NotFound,
    #[error("That product is not available.")]
    #[status(404)]
    ProductUnavailable,
    #[error("Only pending orders can be modified.")]
    #[status(409)]
    NotPending,
}

impl OrderStatus {
    /// The status an order has after `event`. This is the only place that says which moves are legal.
    pub fn after(self, event: &OrderEvent) -> Result<Self, OrderError> {
        match (self, event) {
            (Self::Pending, OrderEvent::Created { .. } | OrderEvent::ItemAdded { .. }) => Ok(Self::Pending),
            (Self::Pending, OrderEvent::Submitted) => Ok(Self::Submitted),
            (Self::Pending, OrderEvent::Cancelled { .. }) => Ok(Self::Cancelled),
            (Self::Submitted | Self::Completed | Self::Cancelled, _) => Err(OrderError::NotPending),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CANCELLED: OrderEvent = OrderEvent::Cancelled {
        reason: CancelReason::Requested,
    };

    #[test]
    fn a_pending_order_can_be_submitted_or_cancelled() {
        assert_eq!(
            OrderStatus::Pending.after(&OrderEvent::Submitted),
            Ok(OrderStatus::Submitted)
        );
        assert_eq!(OrderStatus::Pending.after(&CANCELLED), Ok(OrderStatus::Cancelled));
    }

    #[test]
    fn a_closed_order_refuses_every_event() {
        for status in [OrderStatus::Submitted, OrderStatus::Completed, OrderStatus::Cancelled] {
            assert_eq!(status.after(&OrderEvent::Submitted), Err(OrderError::NotPending));
            assert_eq!(status.after(&CANCELLED), Err(OrderError::NotPending));
        }
    }

    #[test]
    fn events_keep_their_stored_shape() {
        let stored = serde_json::json!({ "type": "cancelled", "reason": "requested" });

        assert_eq!(serde_json::to_value(CANCELLED).unwrap(), stored);
        assert_eq!(serde_json::from_value::<OrderEvent>(stored).unwrap(), CANCELLED);
    }
}
