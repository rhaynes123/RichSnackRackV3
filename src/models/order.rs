use laravel::db::Json;
use laravel::model::{BelongsTo, HasMany, model};
use laravel::numeric::Decimal;
use laravel::prelude::Enum;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::features::orders::events::OrderEvent;
use crate::models::Customer;

/// The current state of an order. Only `features::orders::commands` writes to it.
#[model]
pub struct Order {
    pub id: Uuid,
    pub customer_id: Uuid,
    #[default]
    pub status: OrderStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub customer: BelongsTo<Customer>,
    #[has_many]
    pub items: HasMany<OrderItem>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum, async_graphql::Enum)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    Pending,
    Submitted,
    Completed,
    Cancelled,
}

/// A line of an order. It copies the product's name and price, so later catalogue changes don't
/// alter past orders.
#[model]
pub struct OrderItem {
    pub id: Uuid,
    pub order_id: Uuid,
    pub product_id: Uuid,
    pub product_name: String,
    pub price: Decimal,
    pub quantity: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// One entry of an order's append-only history, numbered from 1 within the order.
#[model(table = "order_events")]
pub struct OrderEntry {
    pub id: Uuid,
    pub order_id: Uuid,
    pub version: i32,
    pub event: Json<OrderEvent>,
    pub created_at: Timestamp,
}
