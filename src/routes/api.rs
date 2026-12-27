use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::{api_names, api_titles, suggest};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.get("/suggest", suggest::index);
    route.get("/titles", api_titles::index);
    route.get("/titles/{title}", api_titles::show);
    route.get("/names/{name}", api_names::show);
}
