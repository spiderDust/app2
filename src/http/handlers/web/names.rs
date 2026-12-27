use laravel::inertia::{self, Page, props};

use crate::models::{Credit, Name};

pub async fn show(name: Name) -> laravel::Result<Page> {
    let credits = Credit::query()
        .with(Credit::title)
        .filter(Credit::name_id.eq(name.id))
        .order_by(Credit::id.asc())
        .limit(50)
        .get()
        .await?;

    Ok(inertia::render("Names/Show", props! { name, credits }))
}
