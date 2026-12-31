mod support;

use app::models::{Product, SearchKind, SearchLog, User};
use laravel::ai;
use laravel::http::client;
use laravel::model::update;
use laravel::testing::prelude::*;
use support::{axis, embed_as, product};

#[laravel::test]
async fn the_menu_lists_active_products_without_logging(app: Application) -> laravel::Result<()> {
    let hidden = Product::factory().inactive().create().await?;

    app.get("/products")
        .await
        .assert_ok()
        .assert_see("Snickers")
        .assert_see("$1.50")
        .assert_dont_see(&hidden.name);
    app.get("/products?search=%20").await.assert_ok().assert_see("Snickers");

    app.assert_database_empty("search_logs").await;

    Ok(())
}

#[laravel::test]
async fn a_text_match_ignores_case_and_never_asks_for_an_embedding(app: Application) -> laravel::Result<()> {
    let embeddings = ai::fake_embeddings();
    let user = User::factory().create().await?;

    app.get("/products?search=CHEDDAR")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Goldfish Crackers")
        .assert_dont_see("Snickers");

    embeddings.assert_nothing_generated();
    let log = SearchLog::query().sole().await?;
    assert_eq!((log.kind, log.like_count, log.semantic_count), (SearchKind::Like, 3, 0));
    assert_eq!(
        (log.term.as_str(), log.user_id, log.top_distance),
        ("CHEDDAR", Some(user.id), None)
    );

    Ok(())
}

#[laravel::test]
async fn wildcards_in_a_search_are_plain_text(app: Application) {
    let _embeddings = embed_as(|_| axis(0));

    app.get("/products?search=%25")
        .await
        .assert_ok()
        .assert_dont_see("Snickers");
}

#[laravel::test]
async fn a_search_without_text_matches_finds_the_nearest_products_first(app: Application) -> laravel::Result<()> {
    let mut near = axis(0);
    near[1] = 0.5;
    for (name, vector) in [("Orange", axis(0)), ("Snickers", near), ("CLIF Bar", axis(1))] {
        let mut product = product(name).await?;
        update!(product {
            description_embedding: laravel::db::Vector::from(vector)
        })
        .await?;
    }
    let _embeddings = embed_as(|_| axis(0));

    app.get("/products?search=citrus")
        .await
        .assert_ok()
        .assert_see_in_order(&["Orange", "Snickers"])
        .assert_dont_see("CLIF Bar")
        .assert_dont_see("Lays Chips");

    let log = SearchLog::query().sole().await?;
    assert_eq!(
        (log.kind, log.like_count, log.semantic_count),
        (SearchKind::Semantic, 0, 2)
    );
    assert!(log.top_distance.is_some_and(|distance| distance.abs() < 1e-6));
    assert_eq!(log.matches.len(), 2);

    Ok(())
}

#[laravel::test]
async fn a_search_survives_an_embedding_outage(app: Application) -> laravel::Result<()> {
    let _outage = client::fake().with("*", client::failed_connection());

    app.get("/products?search=citrus")
        .await
        .assert_ok()
        .assert_see("Semantic search is unavailable")
        .assert_dont_see("Snickers");

    assert_eq!(SearchLog::query().sole().await?.kind, SearchKind::SemanticUnavailable);

    Ok(())
}
