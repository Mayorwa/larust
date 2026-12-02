use laravel::prelude::*;

use crate::http::handlers::welcome;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/_check", async || "Clean your lenses");

    route.fallback(async || laravel::abort(404));
}
