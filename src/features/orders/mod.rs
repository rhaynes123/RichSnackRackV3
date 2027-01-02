pub mod cancellations;
pub mod commands;
pub mod events;
pub mod items;
pub mod submissions;
pub mod summary;

use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::ValidRequest;
use laravel::view::View;

use self::events::OrderError;
use self::summary::{OrderSummary, product_ids};
use crate::models::{Customer, Order, OrderItem, OrderStatus, Product, Review, User};

/// The logged-in user's submitted and completed orders.
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<View> {
    let orders = history(&user).await?;

    Ok(view("orders.index", data! { orders }))
}

/// A user's submitted and completed orders, newest first, with the reviews that user wrote.
pub async fn history(user: &User) -> laravel::Result<Vec<OrderSummary>> {
    let orders = Order::query()
        .with(Order::items.query(|items| items.order_by(OrderItem::created_at)))
        .has_where(Order::customer, Customer::user_id.eq(user.id))
        .filter(Order::status.is_in([OrderStatus::Submitted, OrderStatus::Completed]))
        .order_by(Order::created_at.desc())
        .order_by(Order::id.desc())
        .get()
        .await?;
    let reviews = Review::query()
        .filter(Review::user_id.eq(user.id) & Review::product_id.is_in(product_ids(&orders)))
        .order_by(Review::created_at.desc())
        .get()
        .await?;

    Ok(OrderSummary::list(orders, reviews))
}

/// Everyone's orders, 50 a page and newest first, with their customers and items.
pub async fn recent() -> laravel::Result<Paginator<Order>> {
    Order::query()
        .with((
            Order::customer,
            Order::items.query(|items| items.order_by(OrderItem::created_at)),
        ))
        .order_by(Order::created_at.desc())
        .order_by(Order::id.desc())
        .paginate(50)
        .await
}

#[laravel::query]
pub struct Preselect {
    product: Option<Uuid>,
}

/// An empty order. Nothing is stored until the first product is added.
pub async fn create(Query(query): Query<Preselect>) -> laravel::Result<View> {
    let products = menu().await?;

    Ok(view(
        "orders.edit",
        data! { products, summary => None::<OrderSummary>, selected => query.product },
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct NewItem {
    #[validate(required)]
    pub product_id: Uuid,
}

/// Start an order with its first product.
pub async fn store(input: ValidRequest<NewItem>) -> laravel::Result<Response> {
    let order = commands::start(input.product_id).await?;
    let url = route!(edit, &order)?;

    Ok(updated(input.request(), order, input.product_id)
        .await?
        .with_header("HX-Push-Url", url))
}

/// The confirmation page.
pub async fn show(order: Order) -> View {
    view("orders.show", data! { order })
}

pub async fn edit(order: Order) -> laravel::Result<View> {
    if order.status != OrderStatus::Pending {
        return Err(OrderError::NotPending.into());
    }

    editor(order, None).await
}

/// Answer a change to an order: HTMX gets the new order markup, and a browser without JavaScript
/// is sent to the whole page.
async fn updated(request: &Request, order: Order, added: Uuid) -> laravel::Result<Response> {
    if request.header("HX-Request").is_none() {
        return Ok(redirect!(edit, &order).into_response());
    }

    Ok(editor(order, Some(added)).await?.fragment("order").into_response())
}

async fn editor(mut order: Order, selected: Option<Uuid>) -> laravel::Result<View> {
    order
        .load(Order::items.query(|items| items.order_by(OrderItem::created_at)))
        .await?;
    let summary = OrderSummary::list(vec![order], Vec::new()).pop();
    let products = menu().await?;

    Ok(view("orders.edit", data! { products, summary, selected }))
}

async fn menu() -> laravel::Result<Vec<Product>> {
    Product::query()
        .filter(Product::is_active.eq(true))
        .order_by(Product::name)
        .get()
        .await
}
