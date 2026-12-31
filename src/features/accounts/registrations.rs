use laravel::auth::Auth;
use laravel::db;
use laravel::hash::Password;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::view::View;

use crate::features::home;
use crate::models::{Customer, User};

pub async fn create() -> View {
    view("accounts.register", data! {})
}

#[laravel::input]
#[validate(anyone)]
pub struct SignUp {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, max_length(255))]
    phone_number: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

/// Create an account and give it the guest orders placed with the same email and phone number.
pub async fn store(auth: Auth<User>, Valid(form): Valid<SignUp>) -> laravel::Result<Redirect> {
    let user = db::transaction(async |_| {
        let user = create!(User {
            email: &form.email,
            phone_number: &form.phone_number,
            password: &form.password,
        })
        .await?;
        update!(
            Customer::query().filter(
                Customer::user_id.is_null()
                    & Customer::email.eq(&form.email)
                    & Customer::phone_number.eq(&form.phone_number)
            ) { user_id: user.id }
        )
        .await?;

        Ok(user)
    })
    .await?;

    auth.login(&user).await?;

    Ok(Redirect::intended(home::index, ()))
}
