use laravel::prelude::*;

use crate::http::handlers::web;

pub fn routes(route: &mut Router) {
    route.get("/", web::home::index);
    route.get("/titles/{title}", web::titles::show);
    route.get("/names/{name}", web::names::show);

    route.fallback(async || laravel::abort(404));
}
