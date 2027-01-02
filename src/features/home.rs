use laravel::prelude::*;
use laravel::view::View;

use crate::features::orders;

pub async fn index() -> laravel::Result<View> {
    let orders = orders::recent().await?;

    Ok(view("home", data! { orders }))
}
