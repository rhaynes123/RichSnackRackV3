mod support;

use app::features::orders;
use app::features::orders::commands;
use app::features::orders::events::OrderEvent;
use app::models::{Customer, CustomerKind, Order, OrderEntry, OrderItem, OrderStatus, Product, Review, User};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use support::{event_types, latest_order, lines, product};

#[laravel::test]
async fn opening_a_new_order_lists_active_products_and_stores_nothing(app: Application) -> laravel::Result<()> {
    let hidden = Product::factory().inactive().create().await?;

    app.get("/orders/create")
        .await
        .assert_ok()
        .assert_see("Snickers")
        .assert_dont_see(&hidden.name);
    app.assert_database_empty("orders").await;

    Ok(())
}

#[laravel::test]
async fn the_first_product_starts_an_order_for_a_guest(app: Application) -> laravel::Result<()> {
    let snickers = product("Snickers").await?;

    let response = app.post("/orders").form([("product_id", snickers.id)]).await;

    let order = latest_order().await?;
    response.assert_redirect_to_route(orders::edit, &order);
    assert_eq!(order.status, OrderStatus::Pending);
    assert_eq!(lines(&order).await?, [("Snickers".to_owned(), 1)]);
    assert_eq!(event_types(&order).await?, ["created", "item_added"]);
    let customer = Customer::find_or_fail(order.customer_id).await?;
    assert_eq!((customer.kind, customer.name.as_str()), (CustomerKind::Guest, "Guest"));

    Ok(())
}

#[laravel::test]
async fn adding_the_same_product_again_raises_its_quantity(app: Application) -> laravel::Result<()> {
    let snickers = product("Snickers").await?;
    let orange = product("Orange").await?;
    let order = commands::start(snickers.id).await?;

    for id in [snickers.id, orange.id] {
        app.post(format!("/orders/{}/items", order.id))
            .form([("product_id", id)])
            .await
            .assert_redirect();
    }

    assert_eq!(
        lines(&order).await?,
        [("Orange".to_owned(), 1), ("Snickers".to_owned(), 2)]
    );
    app.get(format!("/orders/{}/edit", order.id))
        .await
        .assert_ok()
        .assert_see("$4.75");

    Ok(())
}

#[laravel::test]
async fn history_records_the_price_the_order_charges(app: Application) -> laravel::Result<()> {
    let mut snickers = product("Snickers").await?;
    let order = commands::start(snickers.id).await?;
    update!(snickers {
        name: "Snickers XL",
        price: Decimal::from(9),
    })
    .await?;

    app.post(format!("/orders/{}/items", order.id))
        .form([("product_id", snickers.id)])
        .await
        .assert_redirect();

    let entry = OrderEntry::query()
        .filter(OrderEntry::order_id.eq(order.id))
        .order_by(OrderEntry::version.desc())
        .first_or_fail()
        .await?;
    let item = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .sole()
        .await?;
    assert_eq!((item.product_name.as_str(), item.quantity), ("Snickers", 2));
    assert_eq!(
        *entry.event,
        OrderEvent::ItemAdded {
            product_id: snickers.id,
            product_name: item.product_name,
            price: item.price,
            quantity: 1,
        }
    );

    Ok(())
}

#[laravel::test]
async fn htmx_gets_only_the_order_and_its_new_url(app: Application) -> laravel::Result<()> {
    let snickers = product("Snickers").await?;

    let response = app
        .post("/orders")
        .header("HX-Request", "true")
        .form([("product_id", snickers.id)])
        .await;

    let order = latest_order().await?;
    response
        .assert_ok()
        .assert_header("HX-Push-Url", &route!(orders::edit, &order)?)
        .assert_see("Editing Order")
        .assert_dont_see("<html");

    Ok(())
}

#[laravel::test]
async fn an_unavailable_product_leaves_no_order_behind(app: Application) -> laravel::Result<()> {
    let hidden = Product::factory().inactive().create().await?;

    app.post("/orders")
        .form([("product_id", hidden.id)])
        .await
        .assert_not_found();

    app.assert_database_empty("orders").await;
    app.assert_database_empty("customers").await;

    Ok(())
}

#[laravel::test]
async fn an_order_with_an_unknown_id_is_not_found(app: Application) {
    let unknown = laravel::str::uuid7();

    app.get(format!("/orders/{unknown}/edit")).await.assert_not_found();
    app.post(format!("/orders/{unknown}/submission"))
        .await
        .assert_not_found();
    app.post(format!("/orders/{unknown}/cancellation"))
        .await
        .assert_not_found();
}

#[laravel::test]
async fn a_logged_in_user_submits_an_order_in_their_name(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let order = commands::start(product("Snickers").await?.id).await?;

    app.post(format!("/orders/{}/submission", order.id))
        .acting_as(&user)
        .await
        .assert_redirect_to_route(orders::show, &order);

    let order = Order::find_or_fail(order.id).await?;
    let customer = Customer::find_or_fail(order.customer_id).await?;
    assert_eq!(order.status, OrderStatus::Submitted);
    assert_eq!(customer.user_id, Some(user.id));
    assert_eq!(customer.kind, CustomerKind::Registered);
    assert_eq!(customer.email.as_ref(), Some(&user.email));
    assert_eq!(event_types(&order).await?, ["created", "item_added", "submitted"]);

    Ok(())
}

#[laravel::test]
async fn a_guest_is_asked_for_details_before_the_order_is_submitted(app: Application) -> laravel::Result<()> {
    let order = commands::start(product("Snickers").await?.id).await?;

    app.post(format!("/orders/{}/submission", order.id))
        .await
        .assert_redirect_to(format!("/orders/{}/customer", order.id));

    assert_eq!(Order::find_or_fail(order.id).await?.status, OrderStatus::Pending);

    Ok(())
}

#[laravel::test]
async fn a_closed_order_refuses_every_change(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let snickers = product("Snickers").await?;
    let order = commands::start(snickers.id).await?;
    let url = format!("/orders/{}", order.id);
    app.post(format!("{url}/cancellation")).await.assert_redirect_to(&url);

    app.get(format!("{url}/edit")).await.assert_bad_request();
    app.get(format!("{url}/customer")).await.assert_bad_request();
    app.post(format!("{url}/items"))
        .form([("product_id", snickers.id)])
        .await
        .assert_bad_request();
    app.post(format!("{url}/submission"))
        .acting_as(&user)
        .await
        .assert_bad_request();
    app.post(format!("{url}/cancellation")).await.assert_bad_request();
    app.post(format!("{url}/customer"))
        .form([("name", "Ada"), ("email", "ada@example.com"), ("phone_number", "555")])
        .await
        .assert_bad_request();

    let order = Order::find_or_fail(order.id).await?;
    assert_eq!(order.status, OrderStatus::Cancelled);
    assert_eq!(lines(&order).await?, [("Snickers".to_owned(), 1)]);
    assert_eq!(event_types(&order).await?, ["created", "item_added", "cancelled"]);

    Ok(())
}

#[laravel::test]
async fn only_pending_orders_older_than_a_day_expire(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let snickers = product("Snickers").await?.id;
    let stale = commands::start(snickers).await?;
    let submitted = commands::start(snickers).await?;
    commands::submit(submitted.id, Some(&user)).await?;
    app.travel(25.hours());
    let fresh = commands::start(snickers).await?;

    app.tick("expire-stale-orders").await?;

    assert_eq!(Order::find_or_fail(stale.id).await?.status, OrderStatus::Cancelled);
    assert_eq!(Order::find_or_fail(submitted.id).await?.status, OrderStatus::Submitted);
    assert_eq!(Order::find_or_fail(fresh.id).await?.status, OrderStatus::Pending);

    Ok(())
}

#[laravel::test]
async fn history_shows_only_the_users_own_closed_orders_and_reviews(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let snickers = product("Snickers").await?;
    let orange = product("Orange").await?;
    let mine = commands::start(snickers.id).await?;
    commands::add_item(mine.id, orange.id).await?;
    commands::submit(mine.id, Some(&user)).await?;
    let pending = commands::start(snickers.id).await?;
    let theirs = commands::start(snickers.id).await?;
    commands::submit(theirs.id, Some(&other)).await?;
    create!(Review {
        user: &user,
        product: &snickers,
        title: "My favourite",
        comment: "Yes"
    })
    .await?;
    create!(Review {
        user: &other,
        product: &orange,
        title: "Not mine",
        comment: "No"
    })
    .await?;

    app.get("/orders")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see(&mine.id.to_string())
        .assert_see("$3.25")
        .assert_see("My favourite")
        .assert_see("Write a review")
        .assert_dont_see("Not mine")
        .assert_dont_see(&pending.id.to_string())
        .assert_dont_see(&theirs.id.to_string());

    Ok(())
}

#[laravel::test]
async fn history_needs_a_login(app: Application) {
    app.get("/orders").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_home_page_lists_orders_with_their_products(app: Application) -> laravel::Result<()> {
    app.get("/").await.assert_ok().assert_see("No orders found");
    let order = commands::start(product("CLIF Bar").await?.id).await?;

    app.get("/")
        .await
        .assert_ok()
        .assert_see(&format!("/orders/{}/edit", order.id))
        .assert_see("CLIF Bar")
        .assert_see("$3.50");

    Ok(())
}

#[laravel::test]
async fn the_home_and_sales_pages_list_items_in_the_order_they_were_added(app: Application) -> laravel::Result<()> {
    let order = commands::start(product("Snickers").await?.id).await?;
    let orange = product("Orange").await?;
    commands::add_item(order.id, orange.id).await?;
    let mut first = OrderItem::query()
        .filter(OrderItem::product_id.eq(orange.id))
        .sole()
        .await?;
    update!(first {
        created_at: laravel::now() - 1.hours()
    })
    .await?;

    for page in ["/", "/admin/sales"] {
        app.get(page)
            .await
            .assert_ok()
            .assert_see_in_order(&["Orange", "Snickers"]);
    }

    Ok(())
}
