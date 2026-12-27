use laravel::inertia::{self, Page, props};

use crate::models::{Credit, Title};

pub async fn show(title: Title) -> laravel::Result<Page> {
    let credits = Credit::query()
        .with(Credit::name)
        .filter(Credit::title_id.eq(title.id))
        .order_by(Credit::ordering.asc())
        .order_by(Credit::id.asc())
        .get()
        .await?;

    Ok(inertia::render("Titles/Show", props! { title, credits }))
}
