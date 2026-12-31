use std::collections::HashMap;

use laravel::numeric::Decimal;
use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{Order, OrderItem, Review};

/// An order with its totals and the reviews of its products, ready for a view. The order's items
/// must be loaded.
#[derive(Serialize)]
pub struct OrderSummary {
    pub order: Order,
    pub lines: Vec<OrderLine>,
    pub total: Decimal,
}

#[derive(Serialize)]
pub struct OrderLine {
    pub item: OrderItem,
    pub total: Decimal,
    pub reviews: Vec<Review>,
}

impl OrderSummary {
    /// Summarize several orders. `reviews` may cover products from any of them.
    pub fn list(orders: Vec<Order>, reviews: Vec<Review>) -> Vec<Self> {
        let mut by_product: HashMap<Uuid, Vec<Review>> = HashMap::new();
        for review in reviews {
            by_product.entry(review.product_id).or_default().push(review);
        }

        orders.into_iter().map(|order| Self::new(order, &by_product)).collect()
    }

    fn new(order: Order, reviews: &HashMap<Uuid, Vec<Review>>) -> Self {
        let lines: Vec<OrderLine> = order
            .items
            .iter()
            .map(|item| OrderLine {
                total: item.price.clone() * Decimal::from(item.quantity),
                reviews: reviews.get(&item.product_id).cloned().unwrap_or_default(),
                item: item.clone(),
            })
            .collect();

        Self {
            total: lines.iter().map(|line| line.total.clone()).sum(),
            lines,
            order,
        }
    }
}

/// The IDs of every product in `orders`.
pub fn product_ids(orders: &[Order]) -> Vec<Uuid> {
    orders
        .iter()
        .flat_map(|order| order.items.iter())
        .map(|item| item.product_id)
        .collect()
}
