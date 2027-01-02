use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::features::{accounts, admin, customers, home, orders, products, reviews};
use crate::graphql;

pub fn web(route: &mut Router) {
    route.get("/", home::index);
    route.view("/privacy", "privacy");

    route.get("/products", products::index);

    route.get("/orders", orders::index);
    route.get("/orders/create", orders::create);
    route.post("/orders", orders::store);
    route.get("/orders/{order}", orders::show);
    route.get("/orders/{order}/edit", orders::edit);
    route.post("/orders/{order}/items", orders::items::store);
    route.post("/orders/{order}/submission", orders::submissions::store);
    route.post("/orders/{order}/cancellation", orders::cancellations::store);
    route.get("/orders/{order}/customer", customers::create);
    route.post("/orders/{order}/customer", customers::store);

    route.get("/reviews", reviews::index);
    route.get("/reviews/create", reviews::create);
    route.post("/reviews", reviews::store);

    // V2 leaves the admin pages open, and so does this port. Read "Known gaps" in README.md before
    // you deploy it...
    route.get("/admin", admin::index);
    route.get("/admin/embeddings", admin::embeddings::index);
    route.post("/admin/embeddings", admin::embeddings::store);
    route.get("/admin/search-logs", admin::search_logs::index);
    route.get("/admin/sales", admin::sales::index);

    route.get("/register", accounts::registrations::create);
    route.post("/register", accounts::registrations::store);
    route.get("/login", accounts::sessions::create);
    route.post("/login", accounts::sessions::store);
    route.post("/logout", accounts::sessions::destroy);

    route.get("/graphql", graphql::handler::create);
    // The handler accepts only JSON bodies, which another site can't send without a CORS preflight...
    route
        .post("/graphql", graphql::handler::store)
        .without_middleware::<PreventRequestForgery>();

    // Unknown URLs then run the web middleware, so the error page knows who is logged in...
    route.fallback(async || laravel::abort(404));
}
