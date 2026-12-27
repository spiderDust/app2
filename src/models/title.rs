use laravel::model::{HasMany, model};
use laravel::time::Timestamp;

use crate::models::{Credit, UserRating};

#[model(route_key = "imdb_id")]
pub struct Title {
    pub id: i64,
    pub imdb_id: String,
    pub title_type: String,
    pub primary_title: String,
    pub original_title: String,
    #[default]
    pub is_adult: bool,
    pub start_year: Option<i32>,
    pub end_year: Option<i32>,
    pub runtime_minutes: Option<i32>,
    pub tagline: Option<String>,
    pub plot_outline: Option<String>,
    pub primary_image_url: Option<String>,
    #[default]
    pub popularity: i32,
    pub average_rating: Option<f64>,
    #[default]
    pub num_votes: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub credits: HasMany<Credit>,
    #[has_many]
    pub ratings: HasMany<UserRating>,
}
