use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Name, Title};

#[model]
pub struct Credit {
    pub id: i64,
    pub title_id: i64,
    pub name_id: i64,
    pub category: String,
    pub job: Option<String>,
    pub characters: Option<String>,
    #[default]
    pub ordering: i32,
    #[default]
    pub uncredited: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub title: BelongsTo<Title>,
    #[belongs_to]
    pub name: BelongsTo<Name>,
}
