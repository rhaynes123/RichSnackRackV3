mod support;

use app::features::orders::commands;
use app::graphql;
use app::models::{Order, OrderItem, OrderStatus, Product, Review, SearchLog, User};
use laravel::http::client;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::Value;
use support::{latest_order, lines, product};

async fn run(app: &Application, user: Option<&User>, query: &str) -> Value {
    let mut request = app.post("/graphql");
    if let Some(user) = user {
        request = request.acting_as(user);
    }

    request.json(json!({ "query": query })).await.assert_ok().json()
}

/// The committed schema is what API clients read, so a change to it must show up in the diff.
#[test]
fn the_committed_schema_is_current() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/schema.graphql");
    let current = graphql::schema().sdl();
    if std::env::var_os("UPDATE_SCHEMA").is_some() {
        std::fs::write(path, &current).unwrap();
    }

    let committed = std::fs::read_to_string(path).unwrap_or_default();
    assert!(
        committed == current,
        "run `UPDATE_SCHEMA=1 cargo test --test graphql` and commit schema.graphql"
    );
}

#[laravel::test]
async fn products_are_paged_filtered_and_sorted(app: Application) -> laravel::Result<()> {
    let hidden = Product::factory().inactive().create().await?;

    let first = run(
        &app,
        None,
        r#"{ products(first: 1, where: { name: { contains: "bar" } }, order: { price: DESC }) {
            nodes { name price } pageInfo { hasNextPage endCursor } } }"#,
    )
    .await;
    assert_eq!(
        first["data"]["products"]["nodes"],
        json!([{ "name": "CLIF Bar", "price": "3.50" }])
    );
    assert_eq!(first["data"]["products"]["pageInfo"]["hasNextPage"], true);

    let cursor = first["data"]["products"]["pageInfo"]["endCursor"].as_str().unwrap();
    let second = run(
        &app,
        None,
        &format!(
            r#"{{ products(first: 1, after: "{cursor}", where: {{ name: {{ contains: "bar" }} }}, order: {{ price: DESC }}) {{
                nodes {{ name }} pageInfo {{ hasNextPage }} }} }}"#
        ),
    )
    .await;
    assert_eq!(second["data"]["products"]["nodes"], json!([{ "name": "Kind Bar" }]));
    assert_eq!(second["data"]["products"]["pageInfo"]["hasNextPage"], false);

    let all = run(&app, None, "{ products(first: 50) { nodes { name } } }").await;
    assert_eq!(all["data"]["products"]["nodes"].as_array().unwrap().len(), 10);
    assert!(!all.to_string().contains(&hidden.name));

    Ok(())
}

#[laravel::test]
async fn private_fields_do_not_exist(app: Application) {
    for query in [
        "{ products { nodes { descriptionEmbedding } } }",
        r#"{ reviewsForProduct(productId: "019bfb1e-0000-7000-8000-000000000000") { nodes { user } } }"#,
    ] {
        let response = run(&app, None, query).await;
        assert!(
            response["errors"][0]["message"]
                .as_str()
                .unwrap()
                .contains("Unknown field")
        );
    }
}

#[laravel::test]
async fn guests_cannot_use_private_queries_or_mutations(app: Application) -> laravel::Result<()> {
    let snickers = product("Snickers").await?.id;
    let order = commands::start(snickers).await?.id;

    for query in [
        "{ me { userId } }".to_owned(),
        "{ myOrderHistory { orderId } }".to_owned(),
        format!(r#"{{ order(id: "{order}") {{ id }} }}"#),
        format!(r#"mutation {{ addItemToOrder(input: {{ productId: "{snickers}" }}) {{ orderId }} }}"#),
        format!(r#"mutation {{ submitOrder(input: {{ orderId: "{order}" }}) {{ __typename }} }}"#),
        format!(r#"mutation {{ cancelOrder(input: {{ orderId: "{order}" }}) {{ __typename }} }}"#),
        format!(
            r#"mutation {{ createReview(input: {{ productId: "{snickers}", title: "a", comment: "b" }}) {{ __typename }} }}"#
        ),
    ] {
        let response = run(&app, None, &query).await;
        assert_eq!(
            response["errors"][0]["extensions"]["code"], "AUTH_NOT_AUTHENTICATED",
            "{query}"
        );
    }
    app.assert_database_count("orders", 1).await;
    app.assert_database_empty("reviews").await;

    Ok(())
}

#[laravel::test]
async fn an_order_goes_from_first_item_to_history(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let snickers = product("Snickers").await?.id;

    run(
        &app,
        Some(&user),
        &format!(r#"mutation {{ addItemToOrder(input: {{ productId: "{snickers}" }}) {{ orderId }} }}"#),
    )
    .await;
    let order = latest_order().await?;
    let added = run(
        &app,
        Some(&user),
        &format!(
            r#"mutation {{ addItemToOrder(input: {{ orderId: "{}", productId: "{snickers}" }}) {{ items {{ productName quantity price }} }} }}"#,
            order.id
        ),
    )
    .await;
    assert_eq!(
        added["data"]["addItemToOrder"]["items"],
        json!([{ "productName": "Snickers", "quantity": 2, "price": "1.50" }])
    );

    let submit = format!(
        r#"mutation {{ submitOrder(input: {{ orderId: "{}" }}) {{ __typename ... on OrderSubmitted {{ orderId }} }} }}"#,
        order.id
    );
    assert_eq!(
        run(&app, Some(&user), &submit).await["data"]["submitOrder"],
        json!({ "__typename": "OrderSubmitted", "orderId": order.id })
    );
    assert_eq!(
        run(&app, Some(&user), &submit).await["data"]["submitOrder"]["__typename"],
        "InvalidOrderStatus"
    );

    let history = run(&app, Some(&user), "{ myOrderHistory { orderId orderStatus quantity } }").await;
    assert_eq!(
        history["data"]["myOrderHistory"],
        json!([{ "orderId": order.id, "orderStatus": "SUBMITTED", "quantity": 2 }])
    );

    Ok(())
}

#[laravel::test]
async fn someone_elses_order_is_null(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let order = commands::start(product("Snickers").await?.id).await?;
    commands::submit(order.id, Some(&owner)).await?;
    let query = format!(r#"{{ order(id: "{}") {{ status customer {{ email }} }} }}"#, order.id);

    assert_eq!(
        run(&app, Some(&owner), &query).await["data"]["order"],
        json!({ "status": "SUBMITTED", "customer": { "email": owner.email } })
    );
    assert_eq!(run(&app, Some(&other), &query).await["data"]["order"], Value::Null);

    Ok(())
}

#[laravel::test]
async fn an_order_lists_its_items_in_the_order_they_were_added(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let order = commands::start(product("Snickers").await?.id).await?;
    commands::add_item(order.id, product("Orange").await?.id).await?;
    commands::submit(order.id, Some(&user)).await?;
    let query = format!(r#"{{ order(id: "{}") {{ orderItems {{ productName }} }} }}"#, order.id);

    // Unsorted rows can come back in the right order by luck, but not in both orders...
    for (hours, first, second) in [(1, "Orange", "Snickers"), (2, "Snickers", "Orange")] {
        let mut item = OrderItem::query()
            .filter(OrderItem::product_name.eq(first))
            .sole()
            .await?;
        update!(item {
            created_at: laravel::now() - hours.hours()
        })
        .await?;

        assert_eq!(
            run(&app, Some(&user), &query).await["data"]["order"]["orderItems"],
            json!([{ "productName": first }, { "productName": second }])
        );
    }

    Ok(())
}

#[laravel::test]
async fn cancelling_reports_each_outcome_by_type(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let order = commands::start(product("Snickers").await?.id).await?;
    let cancel = |id| format!(r#"mutation {{ cancelOrder(input: {{ orderId: "{id}" }}) {{ __typename }} }}"#);

    for (id, outcome) in [
        (order.id, "OrderCancelled"),
        (order.id, "InvalidOrderStatus"),
        (laravel::str::uuid7(), "OrderNotFound"),
    ] {
        let response = run(&app, Some(&user), &cancel(id)).await;
        assert_eq!(response["data"]["cancelOrder"]["__typename"], outcome);
    }
    let order = Order::find_or_fail(order.id).await?;
    assert_eq!(order.status, OrderStatus::Cancelled);
    assert_eq!(lines(&order).await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn a_review_shows_a_display_name_and_never_an_email(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let orange = product("Orange").await?;
    let review = |title: &str, id| {
        format!(
            r#"mutation {{ createReview(input: {{ productId: "{id}", title: "{title}", comment: "Yes" }}) {{ __typename }} }}"#
        )
    };

    for (query, outcome) in [
        (review("Juicy", orange.id), "ReviewCreated"),
        (review("Juicy", laravel::str::uuid7()), "ReviewProductNotFound"),
        (review("", orange.id), "ReviewSaveFailed"),
    ] {
        let response = run(&app, Some(&user), &query).await;
        assert_eq!(response["data"]["createReview"]["__typename"], outcome);
    }
    assert_eq!(Review::query().count().await?, 1);

    let reviews = run(
        &app,
        None,
        &format!(
            r#"{{ reviewsForProduct(productId: "{}") {{ nodes {{ title authorDisplayName product {{ name }} }} }} }}"#,
            orange.id
        ),
    )
    .await;
    assert_eq!(
        reviews["data"]["reviewsForProduct"]["nodes"],
        json!([{ "title": "Juicy", "authorDisplayName": user.display_name(), "product": { "name": "Orange" } }])
    );
    assert!(!reviews.to_string().contains(&user.email));

    Ok(())
}

#[laravel::test]
async fn review_text_is_trimmed_before_it_is_checked_and_saved(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let orange = product("Orange").await?.id;
    let longest = "x".repeat(1000);

    for (title, outcome) in [
        (format!("  {longest}  "), "ReviewCreated"),
        (format!("{longest}x"), "ReviewSaveFailed"),
        ("   ".to_owned(), "ReviewSaveFailed"),
    ] {
        let query = format!(
            r#"mutation {{ createReview(input: {{ productId: "{orange}", title: "{title}", comment: " Yes " }}) {{ __typename }} }}"#
        );
        let response = run(&app, Some(&user), &query).await;
        assert_eq!(response["data"]["createReview"]["__typename"], outcome);
    }

    let review = Review::query().sole().await?;
    assert_eq!((review.title, review.comment.as_str()), (longest, "Yes"));

    Ok(())
}

#[laravel::test]
async fn a_search_outage_is_its_own_type(app: Application) {
    let _outage = client::fake().with("*", client::failed_connection());

    let found = run(
        &app,
        None,
        r#"{ searchProducts(term: "orange") { ... on ProductsFound { products { name } } } }"#,
    )
    .await;
    let outage = run(&app, None, r#"{ searchProducts(term: "citrus") { __typename } }"#).await;

    assert_eq!(
        found["data"]["searchProducts"]["products"],
        json!([{ "name": "Orange" }])
    );
    assert_eq!(outage["data"]["searchProducts"]["__typename"], "SemanticUnavailable");
}

#[laravel::test]
async fn only_json_bodies_are_accepted(app: Application) {
    app.post("/graphql")
        .form([("query", "{ hello }")])
        .await
        .assert_status(415);
}

#[laravel::test]
async fn an_expensive_query_is_refused(app: Application) {
    let fields = "a: products(first: 50) { nodes { id name description price } } ".to_owned();
    let query: String = (0..5).map(|n| fields.replacen('a', &format!("a{n}"), 1)).collect();

    let response = run(&app, None, &format!("{{ {query} }}")).await;

    assert!(response["errors"][0]["message"].as_str().unwrap().contains("complex"));
}

#[laravel::test]
async fn one_request_runs_at_most_four_searches(app: Application) -> laravel::Result<()> {
    let searches = |count: usize| -> String {
        let fields: String = (0..count)
            .map(|n| format!(r#"a{n}: searchProducts(term: "orange") {{ __typename }} "#))
            .collect();
        format!("{{ {fields} }}")
    };

    let refused = run(&app, None, &searches(5)).await;
    assert!(refused["errors"][0]["message"].as_str().unwrap().contains("complex"));
    assert_eq!(SearchLog::query().count().await?, 0);

    let allowed = run(&app, None, &searches(4)).await;
    assert_eq!(allowed["errors"], Value::Null);
    assert_eq!(SearchLog::query().count().await?, 4);

    Ok(())
}

#[laravel::test]
async fn history_carries_the_users_review(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let orange = product("Orange").await?;
    let order = commands::start(orange.id).await?;
    commands::submit(order.id, Some(&user)).await?;
    create!(Review {
        user: &user,
        product: &orange,
        title: "Juicy",
        comment: "Yes"
    })
    .await?;

    let history = run(&app, Some(&user), "{ myOrderHistory { reviewTitle } }").await;

    assert_eq!(history["data"]["myOrderHistory"], json!([{ "reviewTitle": "Juicy" }]));

    Ok(())
}
