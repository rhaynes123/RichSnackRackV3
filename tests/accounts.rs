mod support;

use app::features::orders::commands::{self, GuestDetails};
use app::models::{Customer, User};
use laravel::testing::prelude::*;
use support::product;

fn sign_up(phone_number: &str) -> [(&str, &str); 4] {
    [
        ("email", "Ada@Example.com"),
        ("phone_number", phone_number),
        ("password", "snacks123"),
        ("password_confirmation", "snacks123"),
    ]
}

async fn guest_order() -> laravel::Result<Customer> {
    let guest = GuestDetails {
        name: "Ada".into(),
        email: "ada@example.com".into(),
        phone_number: "555-0100".into(),
    };
    let order = commands::start(product("Snickers").await?.id).await?;
    let order = commands::submit_as_guest(order.id, guest).await?;

    Customer::find_or_fail(order.customer_id).await
}

#[laravel::test]
async fn registering_logs_in_and_claims_matching_guest_orders(app: Application) -> laravel::Result<()> {
    let customer = guest_order().await?;

    let registered = app.post("/register").form(sign_up("555-0100")).await;

    registered.assert_redirect_to("/");
    let user = User::query().sole().await?;
    assert_eq!(user.email, "ada@example.com");
    assert_eq!(Customer::find_or_fail(customer.id).await?.user_id, Some(user.id));
    app.get("/")
        .with_cookies_from(&registered)
        .await
        .assert_see("Hello ada@example.com");

    Ok(())
}

#[laravel::test]
async fn a_different_phone_number_claims_nothing(app: Application) -> laravel::Result<()> {
    let customer = guest_order().await?;

    app.post("/register")
        .form(sign_up("555-9999"))
        .await
        .assert_redirect_to("/");

    assert_eq!(Customer::find_or_fail(customer.id).await?.user_id, None);

    Ok(())
}

#[laravel::test]
async fn a_password_needs_eight_characters_and_a_digit(app: Application) {
    for password in ["short1", "nodigitshere"] {
        app.post("/register")
            .form([
                ("email", "ada@example.com"),
                ("phone_number", "555-0100"),
                ("password", password),
                ("password_confirmation", password),
            ])
            .await
            .assert_invalid(&["password"]);
    }
    app.assert_database_empty("users").await;
}

#[laravel::test]
async fn a_user_logs_in_and_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password1")])
        .await
        .assert_invalid(&["email"]);
    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password1")])
        .await;
    login.assert_redirect_to("/");
    app.get("/orders").with_cookies_from(&login).await.assert_ok();

    let logout = app.post("/logout").with_cookies_from(&login).await;
    logout.assert_redirect_to("/");
    app.get("/orders")
        .with_cookies_from(&logout)
        .await
        .assert_redirect_to("/login");

    Ok(())
}
