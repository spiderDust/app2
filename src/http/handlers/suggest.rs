use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Name, Title};

#[derive(Serialize)]
struct TitleSuggestion {
    id: String,
    label: String,
    kind: &'static str,
    year: Option<i32>,
    rating: Option<f64>,
}

#[derive(Serialize)]
struct NameSuggestion {
    id: String,
    label: String,
    kind: &'static str,
}

#[derive(Serialize)]
pub struct Suggestions {
    titles: Vec<TitleSuggestion>,
    names: Vec<NameSuggestion>,
}

#[laravel::query]
pub struct SuggestQuery {
    #[validate(required, min_length(1), max_length(100))]
    pub q: String,
}

pub async fn index(Query(query): Query<SuggestQuery>) -> laravel::Result<Json<Suggestions>> {
    let titles: Vec<Title> = Title::query()
        .filter(Title::primary_title.contains(query.q.clone()) | Title::imdb_id.eq(query.q.clone()))
        .order_by(Title::popularity.asc())
        .order_by(Title::id.asc())
        .limit(6)
        .get()
        .await?;

    let names: Vec<Name> = Name::query()
        .filter(Name::primary_name.contains(query.q.clone()) | Name::imdb_id.eq(query.q.clone()))
        .order_by(Name::popularity.asc())
        .order_by(Name::id.asc())
        .limit(4)
        .get()
        .await?;

    Ok(Json(Suggestions {
        titles: titles
            .into_iter()
            .map(|title| TitleSuggestion {
                id: title.imdb_id,
                label: title.primary_title,
                kind: "title",
                year: title.start_year,
                rating: title.average_rating,
            })
            .collect(),
        names: names
            .into_iter()
            .map(|name| NameSuggestion {
                id: name.imdb_id,
                label: name.primary_name,
                kind: "name",
            })
            .collect(),
    }))
}
