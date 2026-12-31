use laravel::db::Json;
use laravel::model::model;
use laravel::prelude::Enum;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[model]
pub struct SearchLog {
    pub id: Uuid,
    pub user_id: Option<i64>,
    pub term: String,
    pub kind: SearchKind,
    pub like_count: i32,
    pub semantic_count: i32,
    pub top_distance: Option<f64>,
    pub matches: Json<Vec<SearchMatch>>,
    pub created_at: Timestamp,
}

/// How a search was answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SearchKind {
    Like,
    Semantic,
    SemanticUnavailable,
}

/// A product a search returned. A text match has no distance.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SearchMatch {
    pub product_id: Uuid,
    pub distance: Option<f64>,
}
