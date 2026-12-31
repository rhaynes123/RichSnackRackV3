#![allow(dead_code)]

use app::models::{Order, OrderEntry, OrderItem, Product};
use laravel::ai::{self, Embedding};

/// The seeded product called `name`.
pub async fn product(name: &str) -> laravel::Result<Product> {
    Product::query().filter(Product::name.eq(name)).first_or_fail().await
}

/// The order that was created last.
pub async fn latest_order() -> laravel::Result<Order> {
    Order::query().order_by(Order::id.desc()).first_or_fail().await
}

/// Each line of an order as its product name and quantity.
pub async fn lines(order: &Order) -> laravel::Result<Vec<(String, i32)>> {
    let items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .order_by(OrderItem::product_name)
        .get()
        .await?;

    Ok(items
        .into_iter()
        .map(|item| (item.product_name, item.quantity))
        .collect())
}

/// The stored `type` of each event of an order, oldest first.
pub async fn event_types(order: &Order) -> laravel::Result<Vec<String>> {
    let entries = OrderEntry::query()
        .filter(OrderEntry::order_id.eq(order.id))
        .order_by(OrderEntry::version)
        .get()
        .await?;

    Ok(entries
        .iter()
        .map(|entry| {
            serde_json::to_value(&*entry.event).unwrap()["type"]
                .as_str()
                .unwrap()
                .to_owned()
        })
        .collect())
}

/// A unit vector that points along `axis`. Two different axes have a cosine distance of 1.
pub fn axis(axis: usize) -> Vec<f32> {
    let mut vector = vec![0.0; 768];
    vector[axis] = 1.0;
    vector
}

/// Answer every embedding request with the vector that `vector` picks for its text.
pub fn embed_as(vector: impl Fn(&str) -> Vec<f32> + Send + Sync + 'static) -> ai::EmbeddingsFake {
    ai::fake_embeddings().reply_with(move |request| {
        request
            .texts()
            .into_iter()
            .map(|text| Embedding::from(vector(text)))
            .collect()
    })
}
