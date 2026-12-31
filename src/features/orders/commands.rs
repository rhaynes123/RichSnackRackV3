//! Every write to an order. The web pages, the GraphQL API and the hourly expiry all call these
//! functions.
//!
//! Each command locks the order's row, then stores the event and the new state in one transaction.
//! The history and the state can't disagree, and two requests can't both close an order.

use laravel::db::{self, Json};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;

use super::events::{CancelReason, OrderError, OrderEvent};
use crate::models::{Customer, CustomerKind, Order, OrderEntry, OrderItem, OrderStatus, Product, User};

/// Start an order for a guest customer with its first product.
pub async fn start(product_id: Uuid) -> laravel::Result<Order> {
    db::transaction(async |_| {
        let customer = create!(Customer {}).await?;
        let mut order = create!(Order { customer: &customer }).await?;
        let created = OrderEvent::Created {
            customer_id: customer.id,
        };
        record(&mut order, created).await?;
        add_product(&mut order, product_id).await?;

        Ok(order)
    })
    .await
}

/// Add one of a product to a pending order.
pub async fn add_item(order_id: Uuid, product_id: Uuid) -> laravel::Result<Order> {
    db::transaction(async |_| {
        let mut order = lock(order_id).await?;
        add_product(&mut order, product_id).await?;

        Ok(order)
    })
    .await
}

pub enum Submission {
    Submitted(Order),
    /// Nobody is logged in, so the order still needs a name, an email and a phone number.
    NeedsCustomer(Order),
}

/// Submit an order for the logged-in user, if there is one.
pub async fn submit(order_id: Uuid, user: Option<&User>) -> laravel::Result<Submission> {
    db::transaction(async |_| {
        let mut order = lock(order_id).await?;
        order.status.after(&OrderEvent::Submitted)?;
        let Some(user) = user else {
            return Ok(Submission::NeedsCustomer(order));
        };

        let mut customer = Customer::find_or_fail(order.customer_id).await?;
        update!(customer {
            user_id: user.id,
            kind: CustomerKind::Registered,
            name: user.display_name(),
            email: &user.email,
            phone_number: &user.phone_number,
        })
        .await?;
        record(&mut order, OrderEvent::Submitted).await?;

        Ok(Submission::Submitted(order))
    })
    .await
}

pub struct GuestDetails {
    pub name: String,
    pub email: String,
    pub phone_number: String,
}

/// Submit an order for someone without an account.
pub async fn submit_as_guest(order_id: Uuid, guest: GuestDetails) -> laravel::Result<Order> {
    db::transaction(async |_| {
        let mut order = lock(order_id).await?;
        let mut customer = Customer::find_or_fail(order.customer_id).await?;
        update!(customer {
            name: guest.name,
            email: guest.email,
            phone_number: guest.phone_number,
        })
        .await?;
        record(&mut order, OrderEvent::Submitted).await?;

        Ok(order)
    })
    .await
}

pub async fn cancel(order_id: Uuid, reason: CancelReason) -> laravel::Result<Order> {
    db::transaction(async |_| {
        let mut order = lock(order_id).await?;
        record(&mut order, OrderEvent::Cancelled { reason }).await?;

        Ok(order)
    })
    .await
}

/// Cancel pending orders older than 24 hours and return how many were cancelled.
pub async fn expire_stale() -> laravel::Result<usize> {
    let stale = Order::query()
        .filter(Order::status.eq(OrderStatus::Pending) & Order::created_at.lt(laravel::now() - 24.hours()))
        .get()
        .await?;

    let mut expired = 0;
    for order in stale {
        match cancel(order.id, CancelReason::Expired).await {
            Ok(_) => expired += 1,
            // The customer closed the order after the query above read it...
            Err(error) if error.downcast_ref() == Some(&OrderError::NotPending) => {}
            Err(error) => return Err(error),
        }
    }

    Ok(expired)
}

async fn lock(order_id: Uuid) -> laravel::Result<Order> {
    let order = Order::query()
        .filter(Order::id.eq(order_id))
        .lock_for_update()
        .first()
        .await?;

    Ok(order.ok_or(OrderError::NotFound)?)
}

async fn add_product(order: &mut Order, product_id: Uuid) -> laravel::Result<()> {
    let product = Product::query()
        .filter(Product::id.eq(product_id) & Product::is_active.eq(true))
        .first()
        .await?
        .ok_or(OrderError::ProductUnavailable)?;
    let item = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id) & OrderItem::product_id.eq(product.id))
        .first()
        .await?;
    // A line keeps its first name and price, so the history must record those and not the product's...
    let (product_name, price) = match &item {
        Some(item) => (item.product_name.clone(), item.price.clone()),
        None => (product.name, product.price),
    };
    let added = OrderEvent::ItemAdded {
        product_id: product.id,
        product_name: product_name.clone(),
        price: price.clone(),
        quantity: 1,
    };
    record(order, added).await?;

    match item {
        Some(mut item) => update!(item { quantity += 1 }).await?,
        None => {
            create!(OrderItem {
                order_id: order.id,
                product_id: product.id,
                product_name,
                price,
                quantity: 1,
            })
            .await?;
        }
    }

    Ok(())
}

/// Append `event` to the order's history and move the order to the status that follows it. The
/// caller holds the order's row lock, so the next version number is free.
async fn record(order: &mut Order, event: OrderEvent) -> laravel::Result<()> {
    let status = order.status.after(&event)?;
    let entries = OrderEntry::query()
        .filter(OrderEntry::order_id.eq(order.id))
        .count()
        .await?;
    create!(OrderEntry {
        order_id: order.id,
        version: i32::try_from(entries)? + 1,
        event: Json(event),
        created_at: laravel::now(),
    })
    .await?;

    if status != order.status {
        update!(order { status }).await?;
    }

    Ok(())
}
