use std::sync::LazyLock;

use async_graphql::http::GraphiQLSource;
use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::view::Html;

use super::{Schema, Viewer, schema};
use crate::models::User;

static SCHEMA: LazyLock<Schema> = LazyLock::new(schema);

/// The GraphiQL editor. Its page loads scripts from a CDN, so only debug mode serves it.
pub async fn create() -> laravel::Result<Html> {
    laravel::abort_unless(laravel::config().app.debug, 404)?;

    Ok(Html::raw(GraphiQLSource::build().endpoint("/graphql").finish()))
}

pub async fn store(auth: Auth<User>, request: Request) -> laravel::Result<Json<async_graphql::Response>> {
    let is_json = request
        .header("content-type")
        .is_some_and(|value| value.split(';').next() == Some("application/json"));
    laravel::abort_unless(is_json, 415)?;

    let body = request.content().or_abort(400)?;
    let query: async_graphql::Request =
        serde_json::from_slice(body).map_err(|_| laravel::abort_with(400, "The body is not a GraphQL request."))?;

    Ok(Json(SCHEMA.execute(query.data(Viewer(auth.user().await?))).await))
}
