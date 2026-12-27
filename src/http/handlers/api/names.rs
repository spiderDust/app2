use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Credit, Name};

#[derive(Serialize)]
pub struct NameDetail {
    name: Name,
    credits: Vec<Credit>,
}

pub async fn show(name: Name) -> laravel::Result<Json<NameDetail>> {
    let credits = Credit::query()
        .with(Credit::title)
        .filter(Credit::name_id.eq(name.id))
        .order_by(Credit::id.asc())
        .limit(100)
        .get()
        .await?;

    Ok(Json(NameDetail { name, credits }))
}
