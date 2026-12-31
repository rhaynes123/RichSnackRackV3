mod support;

use app::models::{Review, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use support::product;

#[laravel::test]
async fn a_user_reviews_a_product(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let orange = product("Orange").await?;

    app.get(format!("/reviews/create?product={}", orange.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Review Orange");
    app.post("/reviews")
        .acting_as(&user)
        .form([
            ("product_id", orange.id.to_string()),
            ("title", "Juicy".into()),
            ("comment", "Very".into()),
        ])
        .await
        .assert_redirect_to("/reviews");

    let review = Review::query().sole().await?;
    assert_eq!((review.user_id, review.product_id), (user.id, orange.id));
    assert_eq!((review.title.as_str(), review.comment.as_str()), ("Juicy", "Very"));

    Ok(())
}

#[laravel::test]
async fn guests_cannot_write_reviews(app: Application) -> laravel::Result<()> {
    let orange = product("Orange").await?;

    app.get(format!("/reviews/create?product={}", orange.id))
        .await
        .assert_redirect_to("/login");
    app.post("/reviews")
        .form([
            ("product_id", orange.id.to_string()),
            ("title", "Juicy".into()),
            ("comment", "Very".into()),
        ])
        .await
        .assert_redirect_to("/login");
    app.assert_database_empty("reviews").await;

    Ok(())
}

#[laravel::test]
async fn an_invalid_review_is_not_saved(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/reviews")
        .acting_as(&user)
        .form([
            ("product_id", laravel::str::uuid7().to_string()),
            ("title", String::new()),
            ("comment", "x".repeat(1001)),
        ])
        .await
        .assert_invalid(&["product_id", "title", "comment"]);
    app.assert_database_empty("reviews").await;

    Ok(())
}

#[laravel::test]
async fn the_list_filters_by_text_and_by_author_and_hides_emails(app: Application) -> laravel::Result<()> {
    let ada = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let orange = product("Orange").await?;
    let snickers = product("Snickers").await?;
    create!(Review {
        user: &ada,
        product: &orange,
        title: "Juicy",
        comment: "Sunny"
    })
    .await?;
    create!(Review {
        user: &bob,
        product: &snickers,
        title: "Chewy",
        comment: "Nutty"
    })
    .await?;

    app.get("/reviews")
        .await
        .assert_ok()
        .assert_see("Juicy")
        .assert_see("Chewy")
        .assert_see(ada.display_name())
        .assert_dont_see(&ada.email);
    app.get("/reviews?search=orange")
        .await
        .assert_see("Juicy")
        .assert_dont_see("Chewy");
    app.get("/reviews?search=nutty")
        .await
        .assert_see("Chewy")
        .assert_dont_see("Juicy");
    app.get("/reviews?mine=1")
        .acting_as(&ada)
        .await
        .assert_see("Juicy")
        .assert_dont_see("Chewy");

    Ok(())
}

#[laravel::test]
async fn a_guest_has_no_reviews_of_their_own(app: Application) -> laravel::Result<()> {
    let ada = User::factory().create().await?;
    create!(Review {
        user: &ada,
        product: &product("Orange").await?,
        title: "Juicy",
        comment: "Sunny"
    })
    .await?;

    app.get("/reviews?mine=1")
        .await
        .assert_ok()
        .assert_see("No reviews found");

    Ok(())
}
