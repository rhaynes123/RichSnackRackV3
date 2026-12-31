use laravel::foundation::ApplicationBuilder;
use laravel::http::{Next, middleware};
use laravel::model::Users;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::PasswordRule;

use crate::features::orders;
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_services(|app| {
            app.instance(PasswordRule::min(8).numbers());
        })
        .with_auth(|auth, _| {
            auth.session::<Users<User>>();
        })
        .with_routing(|routing, _| {
            routing.web(routes::web).health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(share_user);
            });
        })
        .with_views(|views, _| {
            views.minijinja(|environment| environment.add_filter("money", format_money));
        })
        .with_ticks(|ticks, _| {
            ticks
                .every(1.hours(), expire_stale_orders)
                .name("expire-stale-orders")
                .immediately();
        })
}

pub fn create() -> Application {
    configure().create()
}

/// Give every page the logged-in user, for the navigation bar.
#[middleware]
async fn share_user(request: Request, next: Next) -> laravel::Result<Response> {
    let user: Option<User> = request.user().await?;
    laravel::view::share("user", user);

    Ok(next.run(request).await)
}

async fn expire_stale_orders() -> laravel::Result<()> {
    let expired = orders::commands::expire_stale().await?;
    if expired > 0 {
        tracing::info!(expired, "cancelled stale pending orders");
    }

    Ok(())
}

/// Views receive decimals as text, so that no price passes through a float.
fn format_money(amount: String) -> String {
    amount
        .parse::<Decimal>()
        .map_or(amount, |amount| format!("${amount:.2}"))
}
