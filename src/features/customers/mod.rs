use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::view::View;

use crate::features::orders;
use crate::features::orders::commands::{self, GuestDetails};
use crate::features::orders::events::OrderError;
use crate::models::{Order, OrderStatus};

/// Ask a guest who the order is for, or let them log in and come back to the order.
pub async fn create(session: Session, order: Order) -> laravel::Result<View> {
    if order.status != OrderStatus::Pending {
        return Err(OrderError::NotPending.into());
    }
    session.put("url.intended", route!(orders::edit, &order)?);

    Ok(view("customers.create", data! { order }))
}

#[laravel::input]
#[validate(anyone)]
pub struct GuestForm {
    #[validate(required, max_length(800))]
    name: String,
    // Registration matches guest orders by email, and it lowercases the address too...
    #[transform(lowercase)]
    #[validate(required, email, max_length(800))]
    email: String,
    #[validate(required, max_length(800))]
    phone_number: String,
}

pub async fn store(Params(order_id): Params<Uuid>, Valid(form): Valid<GuestForm>) -> laravel::Result<Redirect> {
    let guest = GuestDetails {
        name: form.name,
        email: form.email,
        phone_number: form.phone_number,
    };
    let order = commands::submit_as_guest(order_id, guest).await?;

    Ok(redirect!(orders::show, &order))
}
