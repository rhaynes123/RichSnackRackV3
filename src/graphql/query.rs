use async_graphql::connection::{self, Connection, Edge};
use async_graphql::{Context, Enum, InputObject, Object, OneofObject, OutputType, SimpleObject, Union};
use laravel::db::Builder;
use laravel::model::{Model, Relation};
use laravel::str::Uuid;

use super::types::{Money, OrderHistoryRow, OrderNode, ProductNode, ReviewNode};
use super::{internal, signed_in, viewer};
use crate::features::orders::history;
use crate::features::products::search::{self, SearchOutcome};
use crate::models::{Customer, Order, OrderItem, Product, Review};

const DEFAULT_PAGE: usize = 10;
const MAX_PAGE: usize = 50;
/// What a search adds to a query's complexity. Each one can call Ollama and writes a log row, so a
/// request has room for only 4.
const SEARCH_COST: usize = 110;

pub struct Query;

#[Object]
impl Query {
    async fn hello(&self) -> &str {
        "Hello from SnackRack GraphQL."
    }

    /// Active products, ordered by name unless `order` says otherwise.
    #[graphql(complexity = "page_cost(first, child_complexity)")]
    async fn products(
        &self,
        first: Option<i32>,
        after: Option<String>,
        #[graphql(name = "where")] filter: Option<ProductFilter>,
        order: Option<ProductSort>,
    ) -> async_graphql::Result<Connection<usize, ProductNode>> {
        let mut products = Product::query().filter(Product::is_active.eq(true));
        if let Some(filter) = filter {
            products = filter.apply(products);
        }
        products = match order {
            Some(ProductSort::Name(SortDirection::Desc)) => products.order_by(Product::name.desc()),
            Some(ProductSort::Price(SortDirection::Asc)) => products.order_by(Product::price.asc()),
            Some(ProductSort::Price(SortDirection::Desc)) => products.order_by(Product::price.desc()),
            Some(ProductSort::Name(SortDirection::Asc)) | None => products.order_by(Product::name.asc()),
        };

        page(products.order_by(Product::id), first, after, ProductNode).await
    }

    async fn product_by_id(&self, id: Uuid) -> async_graphql::Result<Option<ProductNode>> {
        Ok(Product::find(id).await.map_err(internal)?.map(ProductNode))
    }

    /// Reviews of a product, newest first.
    #[graphql(complexity = "page_cost(first, child_complexity)")]
    async fn reviews_for_product(
        &self,
        product_id: Uuid,
        first: Option<i32>,
        after: Option<String>,
    ) -> async_graphql::Result<Connection<usize, ReviewNode>> {
        let reviews = Review::query()
            .with((Review::product, Review::user))
            .filter(Review::product_id.eq(product_id))
            .order_by(Review::created_at.desc())
            .order_by(Review::id.desc());

        page(reviews, first, after, ReviewNode).await
    }

    async fn me(&self, ctx: &Context<'_>) -> async_graphql::Result<Me> {
        let user = signed_in(ctx)?;

        Ok(Me {
            user_id: user.id.to_string(),
            display_name: user.display_name().to_owned(),
        })
    }

    /// One of the logged-in user's orders. Someone else's order is null.
    async fn order(&self, ctx: &Context<'_>, id: Uuid) -> async_graphql::Result<Option<OrderNode>> {
        let user = signed_in(ctx)?;
        let order = Order::query()
            .with((
                Order::customer,
                Order::items.query(|items| items.order_by(OrderItem::created_at)),
            ))
            .has_where(Order::customer, Customer::user_id.eq(user.id))
            .find(id)
            .await
            .map_err(internal)?;

        Ok(order.map(OrderNode))
    }

    /// Every line of the logged-in user's submitted and completed orders, newest order first.
    async fn my_order_history(&self, ctx: &Context<'_>) -> async_graphql::Result<Vec<OrderHistoryRow>> {
        let orders = history(signed_in(ctx)?).await.map_err(internal)?;

        Ok(orders.into_iter().flat_map(OrderHistoryRow::list).collect())
    }

    /// Search by text, then by meaning.
    #[graphql(complexity = "SEARCH_COST + child_complexity")]
    async fn search_products(&self, ctx: &Context<'_>, term: String) -> async_graphql::Result<SemanticSearchPayload> {
        let outcome = search::products(&term, viewer(ctx)).await.map_err(internal)?;

        Ok(match outcome {
            SearchOutcome::Found(products) => ProductsFound {
                products: products.into_iter().map(ProductNode).collect(),
            }
            .into(),
            SearchOutcome::SemanticUnavailable => SemanticUnavailable {
                reason: "Semantic search is unavailable.".to_owned(),
            }
            .into(),
        })
    }
}

#[derive(SimpleObject)]
struct Me {
    user_id: String,
    display_name: String,
}

#[derive(Union)]
enum SemanticSearchPayload {
    Found(ProductsFound),
    Unavailable(SemanticUnavailable),
}

#[derive(SimpleObject)]
struct ProductsFound {
    products: Vec<ProductNode>,
}

#[derive(SimpleObject)]
struct SemanticUnavailable {
    reason: String,
}

#[derive(InputObject)]
struct ProductFilter {
    name: Option<TextFilter>,
    price: Option<PriceFilter>,
}

#[derive(InputObject)]
struct TextFilter {
    eq: Option<String>,
    contains: Option<String>,
}

#[derive(InputObject)]
struct PriceFilter {
    gte: Option<Money>,
    lte: Option<Money>,
}

impl ProductFilter {
    fn apply(self, mut products: Builder<Product>) -> Builder<Product> {
        if let Some(name) = self.name {
            products = products
                .when_some(name.eq, |query, name| query.filter(Product::name.eq(name)))
                .when_some(name.contains, |query, part| query.filter(Product::name.contains(part)));
        }
        if let Some(price) = self.price {
            products = products
                .when_some(price.gte, |query, least| query.filter(Product::price.ge(least.0)))
                .when_some(price.lte, |query, most| query.filter(Product::price.le(most.0)));
        }

        products
    }
}

#[derive(OneofObject)]
enum ProductSort {
    Name(SortDirection),
    Price(SortDirection),
}

#[derive(Clone, Copy, PartialEq, Eq, Enum)]
enum SortDirection {
    Asc,
    Desc,
}

/// What a page adds to a query's complexity: the cost of one row times the rows asked for.
fn page_cost(first: Option<i32>, row: usize) -> usize {
    let rows = first.map_or(DEFAULT_PAGE, |first| usize::try_from(first).unwrap_or(0));

    rows.min(MAX_PAGE) * row
}

/// Read one page of `rows`. A cursor is the row's position, so the query needs a stable order.
async fn page<M, N>(
    rows: Builder<M>,
    first: Option<i32>,
    after: Option<String>,
    node: fn(M) -> N,
) -> async_graphql::Result<Connection<usize, N>>
where
    M: Model,
    N: OutputType,
{
    connection::query(
        after,
        None,
        first,
        None,
        |after: Option<usize>, _, first, _| async move {
            let offset = after.map_or(0, |cursor| cursor.saturating_add(1));
            let size = first.unwrap_or(DEFAULT_PAGE).min(MAX_PAGE);
            // One extra row tells whether another page follows...
            let mut found = rows
                .offset(u64::try_from(offset)?)
                .limit(u64::try_from(size + 1)?)
                .get()
                .await
                .map_err(internal)?;
            let has_next = found.len() > size;
            found.truncate(size);

            let mut page = Connection::new(offset > 0, has_next);
            page.edges.extend(
                found
                    .into_iter()
                    .enumerate()
                    .map(|(index, row)| Edge::new(offset + index, node(row))),
            );

            Ok::<_, async_graphql::Error>(page)
        },
    )
    .await
}
