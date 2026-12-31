use laravel::model::model;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[model]
pub struct Customer {
    pub id: Uuid,
    pub user_id: Option<i64>,
    #[default]
    pub kind: CustomerKind,
    #[default]
    pub name: String,
    pub email: Option<String>,
    pub phone_number: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CustomerKind {
    Guest,
    Registered,
}
