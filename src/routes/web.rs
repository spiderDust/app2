use laravel::prelude::*;

use crate::http::handlers::{names, titles};

pub fn routes(route: &mut Router) {
    route.get("/", titles::index);
    route.get("/titles/{title}", titles::show);
    route.get("/names/{name}", names::show);

    route.fallback(async || laravel::abort(404));
}
