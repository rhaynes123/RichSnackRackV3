mod support;

use app::features::orders::commands;
use app::models::{Product, Review, SearchKind, SearchLog, User};
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;
use support::{axis, embed_as, product};

#[laravel::test]
async fn the_index_links_to_every_admin_page(app: Application) {
    app.get("/admin")
        .await
        .assert_ok()
        .assert_see("/admin/embeddings")
        .assert_see("/admin/search-logs")
        .assert_see("/admin/sales");
}

#[laravel::test]
async fn the_backfill_embeds_active_products_once(app: Application) -> laravel::Result<()> {
    let hidden = Product::factory().inactive().create().await?;
    let embeddings = embed_as(|_| axis(0));
    app.get("/admin/embeddings")
        .await
        .assert_ok()
        .assert_view_has("missing", 10);

    app.post("/admin/embeddings")
        .await
        .assert_session_has("status", "Processed 10 product(s).");
    app.post("/admin/embeddings").await.assert_redirect();

    embeddings.assert_generated_times(10);
    assert!(product("Orange").await?.description_embedding.is_some());
    assert!(Product::find_or_fail(hidden.id).await?.description_embedding.is_none());

    Ok(())
}

#[laravel::test]
async fn one_failed_embedding_does_not_stop_the_backfill(app: Application) -> laravel::Result<()> {
    // A vector of the wrong size stands for a bad reply about one product...
    let _embeddings = embed_as(|text| if text == "Sweet fruit" { Vec::new() } else { axis(0) });

    app.post("/admin/embeddings")
        .await
        .assert_session_has("status", "Processed 9 product(s).")
        .assert_session_has("error", "1 product(s) could not be embedded. Check logs for details.");

    assert!(product("Orange").await?.description_embedding.is_none());
    assert!(product("Snickers").await?.description_embedding.is_some());

    Ok(())
}

async fn log(term: &str, kind: SearchKind, like_count: i32) -> laravel::Result<SearchLog> {
    create!(SearchLog {
        term,
        kind,
        like_count,
        semantic_count: 0,
        matches: Json(Vec::new()),
        created_at: laravel::now(),
    })
    .await
}

#[laravel::test]
async fn the_zero_result_filter_leaves_out_hits_and_outages(app: Application) -> laravel::Result<()> {
    log("found-term", SearchKind::Like, 2).await?;
    log("empty-term", SearchKind::Semantic, 0).await?;
    log("outage-term", SearchKind::SemanticUnavailable, 0).await?;

    app.get("/admin/search-logs")
        .await
        .assert_ok()
        .assert_see_in_order(&["outage-term", "empty-term", "found-term"]);
    app.get("/admin/search-logs?zero_results=1")
        .await
        .assert_ok()
        .assert_see("empty-term")
        .assert_dont_see("found-term")
        .assert_dont_see("outage-term");

    Ok(())
}

#[laravel::test]
async fn search_logs_have_25_rows_a_page(app: Application) -> laravel::Result<()> {
    for number in 0..26 {
        log(&format!("term-{number:02}"), SearchKind::Like, 1).await?;
    }

    app.get("/admin/search-logs")
        .await
        .assert_see("term-25")
        .assert_dont_see("term-00");
    app.get("/admin/search-logs?page=2")
        .await
        .assert_see("term-00")
        .assert_dont_see("term-25");

    Ok(())
}

#[laravel::test]
async fn sales_show_customers_totals_and_reviews(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let snickers = product("Snickers").await?;
    let order = commands::start(snickers.id).await?;
    commands::add_item(order.id, snickers.id).await?;
    commands::submit(order.id, Some(&user)).await?;
    create!(Review {
        user: &user,
        product: &snickers,
        title: "Chewy",
        comment: "Nutty"
    })
    .await?;

    app.get("/admin/sales")
        .await
        .assert_ok()
        .assert_see(&user.email)
        .assert_see("$3.00")
        .assert_see("Chewy");

    Ok(())
}
