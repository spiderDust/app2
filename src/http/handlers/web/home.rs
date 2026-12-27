use laravel::inertia::{self, Page, props};

use crate::models::Title;

pub async fn index() -> laravel::Result<Page> {
    let top_rated = Title::query()
        .filter(Title::average_rating.is_not_null() & Title::num_votes.gt(1000))
        .order_by(Title::average_rating.desc())
        .order_by(Title::num_votes.desc())
        .limit(12)
        .get()
        .await?;

    let popular = Title::query()
        .order_by(Title::popularity.asc())
        .order_by(Title::id.asc())
        .limit(12)
        .get()
        .await?;

    Ok(inertia::render("Home", props! { top_rated, popular }))
}
