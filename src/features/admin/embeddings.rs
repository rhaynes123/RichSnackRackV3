use laravel::prelude::*;
use laravel::view::View;

use crate::features::products::embeddings;

pub async fn index() -> laravel::Result<View> {
    let missing = embeddings::missing().await?.len();

    Ok(view("admin.embeddings", data! { missing }))
}

pub async fn store() -> laravel::Result<Redirect> {
    let result = embeddings::backfill().await?;

    let mut redirect = redirect!(index);
    if result.processed > 0 {
        redirect = redirect.with("status", format!("Processed {} product(s).", result.processed));
    }
    if result.failed > 0 {
        redirect = redirect.with(
            "error",
            format!(
                "{} product(s) could not be embedded. Check logs for details.",
                result.failed
            ),
        );
    }

    Ok(redirect)
}
