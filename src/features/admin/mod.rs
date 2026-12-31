pub mod embeddings;
pub mod sales;
pub mod search_logs;

use laravel::prelude::*;
use laravel::view::View;

pub async fn index() -> View {
    view("admin.index", data! {})
}
