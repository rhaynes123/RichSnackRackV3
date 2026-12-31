use laravel::db::seeder;
use laravel::model::row;
use laravel::numeric::Decimal;

use crate::models::Product;

/// Seed the application's database. Running it again changes nothing.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    products().await
}

const PRODUCTS: [(&str, &str, &str); 10] = [
    ("Snickers", "Classic milk chocolate bar", "1.50"),
    ("Lays Chips", "Salted potato chips", "2.25"),
    ("Orange", "Sweet fruit", "1.75"),
    ("Pop-Tarts", "Classic sweet snack", "1.50"),
    (
        "Cheez-It",
        "Baked cheddar cheese crackers with a rich, sharp flavour",
        "2.00",
    ),
    (
        "Reese's Peanut Butter Cups",
        "Milk chocolate cups filled with smooth, salty peanut butter",
        "1.75",
    ),
    (
        "CLIF Bar",
        "Oat-based energy bar with chocolate chips, packed with protein",
        "3.50",
    ),
    (
        "Goldfish Crackers",
        "Cheddar flavoured bite-sized baked fish-shaped snack crackers",
        "2.25",
    ),
    (
        "Kind Bar",
        "Whole almond and dark chocolate nut bar sweetened with honey",
        "3.00",
    ),
    (
        "Smartfood Popcorn",
        "Air-popped popcorn coated in white cheddar cheese seasoning",
        "2.75",
    ),
];

#[seeder]
pub async fn products() -> laravel::Result<()> {
    let mut rows = Vec::new();
    for (name, description, price) in PRODUCTS {
        rows.push(row!(Product {
            name,
            description,
            price: price.parse::<Decimal>()?
        }));
    }

    Product::upsert(rows, [Product::name], [Product::name]).await?;

    Ok(())
}
