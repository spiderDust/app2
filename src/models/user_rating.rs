use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Title, User};

#[model]
pub struct UserRating {
    pub id: i64,
    pub user_id: u64,
    pub title_id: i64,
    pub score: i32,
    #[default]
    pub is_public: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub title: BelongsTo<Title>,
}
