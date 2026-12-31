use laravel::ai;
use laravel::db::Vector;
use laravel::model::update;

use crate::models::Product;

/// The length of the vectors that `nomic-embed-text` returns and `products` stores.
const DIMENSIONS: usize = 768;

#[derive(Debug, thiserror::Error)]
#[error("the embedding has {0} dimensions and the products table stores {DIMENSIONS}")]
struct WrongDimensions(usize);

/// Turn text into the vector that search compares by meaning.
pub async fn embed(text: &str) -> laravel::Result<Vector> {
    let embedding = ai::embed(text).await?.embedding;
    if embedding.len() != DIMENSIONS {
        return Err(WrongDimensions(embedding.len()).into());
    }

    Ok(embedding.into())
}

/// Active products that search by meaning can't find yet.
pub async fn missing() -> laravel::Result<Vec<Product>> {
    Product::query()
        .filter(Product::is_active.eq(true) & Product::description_embedding.is_null())
        .order_by(Product::name)
        .get()
        .await
}

#[derive(Default)]
pub struct Backfill {
    pub processed: usize,
    pub failed: usize,
}

/// Embed every product that `missing` returns. One failure doesn't stop the rest.
pub async fn backfill() -> laravel::Result<Backfill> {
    let mut result = Backfill::default();
    for mut product in missing().await? {
        let text = product.description.as_deref().unwrap_or(&product.name);
        match embed(text).await {
            Ok(embedding) => {
                update!(product {
                    description_embedding: embedding
                })
                .await?;
                result.processed += 1;
            }
            Err(error) => {
                laravel::report(error.context(format!("couldn't embed product {}", product.id)));
                result.failed += 1;
            }
        }
    }

    Ok(result)
}
