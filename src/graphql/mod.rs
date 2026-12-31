//! The GraphQL API. Resolvers call the same commands and queries as the web pages.

pub mod handler;
mod mutation;
mod query;
mod types;

use async_graphql::{Context, EmptySubscription, Error, ErrorExtensions};

use self::mutation::Mutation;
use self::query::Query;
use crate::models::User;

pub type Schema = async_graphql::Schema<Query, Mutation, EmptySubscription>;

const MAX_DEPTH: usize = 12;
const MAX_COMPLEXITY: usize = 500;

pub fn schema() -> Schema {
    Schema::build(Query, Mutation, EmptySubscription)
        .limit_depth(MAX_DEPTH)
        .limit_complexity(MAX_COMPLEXITY)
        .finish()
}

/// Whoever sent the request. The handler adds one to every request.
struct Viewer(Option<User>);

fn viewer<'a>(ctx: &Context<'a>) -> Option<&'a User> {
    ctx.data_opt::<Viewer>().and_then(|viewer| viewer.0.as_ref())
}

fn signed_in<'a>(ctx: &Context<'a>) -> async_graphql::Result<&'a User> {
    viewer(ctx).ok_or_else(|| {
        Error::new("Log in to use this field.")
            .extend_with(|_, extensions| extensions.set("code", "AUTH_NOT_AUTHENTICATED"))
    })
}

/// Report a server failure and hide its details, which may name tables or hosts, from the client.
fn internal(error: laravel::Error) -> Error {
    laravel::report(error);

    Error::new("Something went wrong. Please try again.")
        .extend_with(|_, extensions| extensions.set("code", "INTERNAL"))
}
