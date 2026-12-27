use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Credit, Title};

#[derive(Serialize)]
pub struct TitleDetail {
    title: Title,
    credits: Vec<Credit>,
}

pub async fn index() -> laravel::Result<Json<Vec<Title>>> {
    let titles = Title::query()
        .order_by(Title::average_rating.desc())
        .order_by(Title::id.asc())
        .limit(50)
        .get()
        .await?;

    Ok(Json(titles))
}

pub async fn show(title: Title) -> laravel::Result<Json<TitleDetail>> {
    let credits = Credit::query()
        .with(Credit::name)
        .filter(Credit::title_id.eq(title.id))
        .order_by(Credit::ordering.asc())
        .get()
        .await?;

    Ok(Json(TitleDetail { title, credits }))
}
