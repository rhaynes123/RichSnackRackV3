mod support;

use app::features::orders::commands;
use app::models::User;
use laravel::testing::prelude::*;
use support::product;

#[laravel::test]
async fn unknown_pages_orders_and_ids_share_the_not_found_page(app: Application) {
    for url in [
        "/nope",
        "/orders/not-an-id",
        "/orders/0190a0a0-0000-7000-8000-000000000000",
    ] {
        app.get(url)
            .await
            .assert_not_found()
            .assert_see("Browse products")
            .assert_see("Error 404");
    }
}

#[laravel::test]
async fn an_unknown_page_still_knows_who_is_logged_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/nope")
        .acting_as(&user)
        .await
        .assert_not_found()
        .assert_see(&user.email);

    Ok(())
}

#[laravel::test]
async fn a_closed_order_says_that_it_is_closed(app: Application) -> laravel::Result<()> {
    let order = commands::start(product("Snickers").await?.id).await?;
    app.post(format!("/orders/{}/cancellation", order.id)).await;

    app.get(format!("/orders/{}/edit", order.id))
        .await
        .assert_status(409)
        .assert_see("This order is closed");

    Ok(())
}

/// No route matches, so the request has no session.
#[laravel::test]
async fn an_error_page_renders_without_a_session(app: Application) {
    app.delete("/products")
        .await
        .assert_status(405)
        .assert_see("Method Not Allowed")
        .assert_see("Back to the home page");
}
