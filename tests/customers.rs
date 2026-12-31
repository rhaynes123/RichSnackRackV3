mod support;

use app::features::orders;
use app::features::orders::commands;
use app::models::{Customer, CustomerKind, Order, OrderStatus, User};
use laravel::testing::prelude::*;
use support::product;

#[laravel::test]
async fn a_guest_submits_an_order_with_their_details(app: Application) -> laravel::Result<()> {
    let order = commands::start(product("Snickers").await?.id).await?;

    app.post(format!("/orders/{}/customer", order.id))
        .form([
            ("name", "Ada"),
            ("email", "Ada@Example.com"),
            ("phone_number", "555-0100"),
        ])
        .await
        .assert_redirect_to_route(orders::show, &order);

    let order = Order::find_or_fail(order.id).await?;
    let customer = Customer::find_or_fail(order.customer_id).await?;
    assert_eq!(order.status, OrderStatus::Submitted);
    assert_eq!(customer.kind, CustomerKind::Guest);
    assert_eq!(customer.name, "Ada");
    assert_eq!(customer.email.as_deref(), Some("ada@example.com"));
    assert_eq!(customer.phone_number.as_deref(), Some("555-0100"));

    Ok(())
}

#[laravel::test]
async fn missing_details_leave_the_order_pending(app: Application) -> laravel::Result<()> {
    let order = commands::start(product("Snickers").await?.id).await?;

    app.post(format!("/orders/{}/customer", order.id))
        .form([("name", "Ada"), ("email", ""), ("phone_number", "")])
        .await
        .assert_invalid(&["email", "phone_number"]);

    assert_eq!(Order::find_or_fail(order.id).await?.status, OrderStatus::Pending);

    Ok(())
}

#[laravel::test]
async fn logging_in_from_checkout_returns_to_the_order(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let order = commands::start(product("Snickers").await?.id).await?;
    let checkout = app.get(format!("/orders/{}/customer", order.id)).await;

    app.post("/login")
        .with_cookies_from(&checkout)
        .form([("email", user.email.as_str()), ("password", "password1")])
        .await
        .assert_redirect_to_route(orders::edit, &order);

    Ok(())
}
