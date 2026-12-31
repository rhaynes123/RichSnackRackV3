use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::ValidRequest;

use super::{NewItem, commands, updated};

pub async fn store(Params(order_id): Params<Uuid>, input: ValidRequest<NewItem>) -> laravel::Result<Response> {
    let order = commands::add_item(order_id, input.product_id).await?;

    updated(input.request(), order, input.product_id).await
}
