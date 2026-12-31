use laravel::model::{BelongsTo, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::{Product, User};

#[model]
pub struct Review {
    pub id: Uuid,
    pub product_id: Uuid,
    pub user_id: i64,
    pub title: String,
    pub comment: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub product: BelongsTo<Product>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}
