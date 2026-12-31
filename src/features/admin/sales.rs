use laravel::prelude::*;
use laravel::view::View;

use crate::features::orders::summary::{OrderSummary, product_ids};
use crate::models::{Order, Review};

pub async fn index() -> laravel::Result<View> {
    let page = Order::query()
        .with((Order::customer, Order::items))
        .order_by(Order::created_at.desc())
        .order_by(Order::id.desc())
        .paginate(50)
        .await?;
    let orders = page.items().to_vec();
    let reviews = Review::query()
        .with((Review::product, Review::user))
        .filter(Review::product_id.is_in(product_ids(&orders)))
        .order_by(Review::created_at.desc())
        .get()
        .await?;
    let orders = OrderSummary::list(orders, reviews);

    Ok(view("admin.sales", data! { page, orders }))
}
