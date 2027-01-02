use laravel::prelude::*;
use laravel::view::View;

use crate::features::orders;
use crate::features::orders::summary::{OrderSummary, product_ids};
use crate::models::Review;

pub async fn index() -> laravel::Result<View> {
    let page = orders::recent().await?;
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
