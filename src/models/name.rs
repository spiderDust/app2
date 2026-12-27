use laravel::model::{HasMany, model};
use laravel::time::Timestamp;

use crate::models::Credit;

#[model(route_key = "imdb_id")]
pub struct Name {
    pub id: i64,
    pub imdb_id: String,
    pub primary_name: String,
    pub birth_year: Option<i32>,
    pub death_year: Option<i32>,
    pub primary_professions: Option<serde_json::Value>,
    pub biography: Option<String>,
    pub primary_image_url: Option<String>,
    #[default]
    pub popularity: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub credits: HasMany<Credit>,
}
