use laravel::prelude::*;
use laravel::str::Uuid;

use super::commands;
use super::events::CancelReason;
use crate::features::orders;

pub async fn store(Params(order_id): Params<Uuid>) -> laravel::Result<Redirect> {
    let order = commands::cancel(order_id, CancelReason::Requested).await?;

    Ok(redirect!(orders::show, &order))
}
