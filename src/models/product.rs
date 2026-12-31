use laravel::db::Vector;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model]
pub struct Product {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub price: Decimal,
    pub image_url: Option<String>,
    #[default]
    pub is_active: bool,
    #[serde(skip)]
    pub description_embedding: Option<Vector>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Makes sample products for tests and seeders. The app itself never uses it.
#[factory(Product)]
pub struct ProductFactory;

impl ProductFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Product> {
        create!(Product {
            name: fake.unique().name(),
            description: fake.sentence(),
            price: Decimal::from(2),
        })
    }

    pub fn inactive(self) -> Self {
        self.state(|product, _| product.is_active(false))
    }
}
