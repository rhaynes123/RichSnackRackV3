pub mod embeddings;
pub mod search;

use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::view::View;

use self::search::SearchOutcome;
use crate::models::User;

#[laravel::query]
pub struct ProductSearch {
    #[default]
    search: String,
}

pub async fn index(auth: Auth<User>, Query(query): Query<ProductSearch>) -> laravel::Result<View> {
    let user = auth.user().await?;
    let (products, unavailable) = match search::products(&query.search, user.as_ref()).await? {
        SearchOutcome::Found(products) => (products, false),
        SearchOutcome::SemanticUnavailable => (Vec::new(), true),
    };

    Ok(view(
        "products.index",
        data! { products, unavailable, search => query.search },
    ))
}
