use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::api;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.get("/suggest", api::suggest::index);
    route.get("/titles", api::titles::index);
    route.get("/titles/{title}", api::titles::show);
    route.get("/names/{name}", api::names::show);
}
