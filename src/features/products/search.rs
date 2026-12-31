use laravel::db::{self, Json};
use laravel::model::create;
use laravel::str::Uuid;

use super::embeddings::embed;
use crate::models::{Product, SearchKind, SearchLog, SearchMatch, User};

/// Products at least this far from the search are left out. 0 is the same meaning, 1 is unrelated.
const MAX_DISTANCE: f64 = 0.3;
const MAX_SEMANTIC_RESULTS: u64 = 10;
const MAX_LOGGED_TERM: usize = 500;

pub enum SearchOutcome {
    Found(Vec<Product>),
    /// No name or description matched, and the embedding service didn't answer.
    SemanticUnavailable,
}

/// Find active products by text, then by meaning when no text matches. A blank term finds them all.
pub async fn products(term: &str, user: Option<&User>) -> laravel::Result<SearchOutcome> {
    let term = term.trim();
    if term.is_empty() {
        let products = active().order_by(Product::name).get().await?;
        return Ok(SearchOutcome::Found(products));
    }

    let products = active()
        .filter(Product::name.contains(term) | Product::description.contains(term))
        .order_by(Product::name)
        .get()
        .await?;
    if !products.is_empty() {
        let matches = products
            .iter()
            .map(|product| SearchMatch {
                product_id: product.id,
                distance: None,
            })
            .collect();
        log(term, user, SearchKind::Like, matches).await;
        return Ok(SearchOutcome::Found(products));
    }

    let nearest = match nearest(term).await {
        Ok(nearest) => nearest,
        Err(error) => {
            laravel::report(error.context("semantic search failed"));
            log(term, user, SearchKind::SemanticUnavailable, Vec::new()).await;
            return Ok(SearchOutcome::SemanticUnavailable);
        }
    };
    let mut products = active()
        .filter(Product::id.is_in(nearest.iter().map(|(id, _)| *id)))
        .get()
        .await?;
    products.sort_by_key(|product| nearest.iter().position(|(id, _)| *id == product.id));

    let matches = nearest
        .into_iter()
        .map(|(product_id, distance)| SearchMatch {
            product_id,
            distance: Some(distance),
        })
        .collect();
    log(term, user, SearchKind::Semantic, matches).await;

    Ok(SearchOutcome::Found(products))
}

fn active() -> db::Builder<Product> {
    Product::query().filter(Product::is_active.eq(true))
}

async fn nearest(term: &str) -> laravel::Result<Vec<(Uuid, f64)>> {
    let distance = Product::description_embedding.cosine_distance(embed(term).await?);

    db::table("products")
        .select(("id", distance.clone().alias("distance")))
        .filter(Product::is_active.eq(true) & distance.clone().lt(MAX_DISTANCE))
        .order_by(distance)
        .limit(MAX_SEMANTIC_RESULTS)
        .get()
        .await
}

/// Record a search for the admin page. A failure is reported and never reaches the customer.
async fn log(term: &str, user: Option<&User>, kind: SearchKind, matches: Vec<SearchMatch>) {
    let count = i32::try_from(matches.len()).unwrap_or(i32::MAX);
    let saved = create!(SearchLog {
        user_id: user.map(|user| user.id),
        term: term.chars().take(MAX_LOGGED_TERM).collect::<String>(),
        kind,
        like_count: if kind == SearchKind::Like { count } else { 0 },
        semantic_count: if kind == SearchKind::Semantic { count } else { 0 },
        top_distance: matches.first().and_then(|best| best.distance),
        matches: Json(matches),
        created_at: laravel::now(),
    })
    .await;

    if let Err(error) = saved {
        laravel::report(error.context("couldn't log a search"));
    }
}
