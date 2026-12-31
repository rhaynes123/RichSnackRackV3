use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::str::Uuid;

use super::commands::{self, Submission};
use crate::features::{customers, orders};
use crate::models::User;

pub async fn store(auth: Auth<User>, Params(order_id): Params<Uuid>) -> laravel::Result<Redirect> {
    let user = auth.user().await?;

    Ok(match commands::submit(order_id, user.as_ref()).await? {
        Submission::Submitted(order) => redirect!(orders::show, &order),
        Submission::NeedsCustomer(order) => redirect!(customers::create, &order),
    })
}
