use laravel::prelude::*;
use laravel::view::View;

use crate::models::Order;

pub async fn index() -> laravel::Result<View> {
    let orders = Order::query()
        .with((Order::customer, Order::items))
        .order_by(Order::created_at.desc())
        .order_by(Order::id.desc())
        .paginate(50)
        .await?;

    Ok(view("home", data! { orders }))
}
