use laravel::auth::Auth;
use laravel::errors::Status;
use laravel::model::create;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::view::View;
use serde::Serialize;

use crate::models::{Product, Review, User};

/// The most characters a title or a comment may have. `NewReview` repeats the number, because
/// `validate` takes only literals.
const MAX_TEXT: usize = 1000;

#[laravel::query]
#[derive(Serialize)]
pub struct ReviewFilters {
    #[default]
    search: String,
    #[default]
    mine: bool,
}

pub async fn index(auth: Auth<User>, Query(filters): Query<ReviewFilters>) -> laravel::Result<View> {
    let user_id = auth.user().await?.map(|user| user.id);
    let search = filters.search.trim();

    let reviews = Review::query()
        .with((Review::product, Review::user))
        .when(!search.is_empty(), |query| {
            query.filter(
                Review::title.contains(search)
                    | Review::comment.contains(search)
                    | Review::product.exists_where(Product::name.contains(search)),
            )
        })
        // Nobody has user ID 0, so a guest who asks for their own reviews sees none...
        .when(filters.mine, |query| {
            query.filter(Review::user_id.eq(user_id.unwrap_or(0)))
        })
        .order_by(Review::created_at.desc())
        .order_by(Review::id.desc())
        .paginate(25)
        .await?
        .appends(&filters);
    let rows: Vec<ReviewRow> = reviews.items().iter().map(ReviewRow::from).collect();

    Ok(view("reviews.index", data! { reviews, rows, filters }))
}

/// What the public may see of a review. The author's email stays on the server.
#[derive(Serialize)]
struct ReviewRow {
    title: String,
    product: String,
    comment: String,
    author: String,
}

impl From<&Review> for ReviewRow {
    fn from(review: &Review) -> Self {
        Self {
            title: review.title.clone(),
            product: review.product.name.clone(),
            comment: review.comment.clone(),
            author: review.user.display_name().to_owned(),
        }
    }
}

#[laravel::query]
pub struct ReviewedProduct {
    product: Uuid,
}

pub async fn create(_user: Authenticated<User>, Query(query): Query<ReviewedProduct>) -> laravel::Result<View> {
    let product = Product::find_or_fail(query.product).await?;

    Ok(view("reviews.create", data! { product }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewReview {
    #[validate(required, exists(Product::id))]
    pub product_id: Uuid,
    #[validate(required, max_length(1000))]
    pub title: String,
    #[validate(required, max_length(1000))]
    pub comment: String,
}

/// Why a review can't be saved.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error, Status)]
pub enum ReviewError {
    #[error("Product not found.")]
    #[status(404)]
    ProductNotFound,
    #[error("The {0} must have between 1 and {MAX_TEXT} characters.")]
    #[status(422)]
    InvalidText(&'static str),
}

/// Save a review. The web form and the GraphQL API both call this. The form's own rules only put an
/// error next to each field.
pub async fn write(user: &User, review: NewReview) -> laravel::Result<Review> {
    let title = checked("title", &review.title)?;
    let comment = checked("comment", &review.comment)?;
    let product = Product::find(review.product_id)
        .await?
        .ok_or(ReviewError::ProductNotFound)?;

    create!(Review {
        user: user,
        product_id: product.id,
        title: title,
        comment: comment,
    })
    .await
}

fn checked<'a>(field: &'static str, text: &'a str) -> Result<&'a str, ReviewError> {
    let text = text.trim();
    if text.is_empty() || text.chars().count() > MAX_TEXT {
        return Err(ReviewError::InvalidText(field));
    }

    Ok(text)
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<NewReview>,
) -> laravel::Result<Redirect> {
    write(&user, form).await?;

    Ok(redirect!(index).with("status", "Thanks for your review."))
}
