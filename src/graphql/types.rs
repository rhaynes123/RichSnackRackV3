//! What each model shows to API clients. A field that isn't listed here can't be queried.

use async_graphql::{InputValueError, InputValueResult, Object, Scalar, ScalarType, SimpleObject, Value};
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::features::orders::summary::{OrderLine, OrderSummary};
use crate::models::{Customer, Order, OrderItem, OrderStatus, Product, Review};

/// An exact decimal number, written as a string so that clients don't round it.
#[derive(Clone)]
pub struct Money(pub Decimal);

#[Scalar(name = "Decimal")]
impl ScalarType for Money {
    fn parse(value: Value) -> InputValueResult<Self> {
        let text = match &value {
            Value::String(text) => text.clone(),
            Value::Number(number) => number.to_string(),
            _ => return Err(InputValueError::expected_type(value)),
        };

        Ok(Self(text.parse()?))
    }

    fn to_value(&self) -> Value {
        Value::String(self.0.to_string())
    }
}

/// A UTC time in RFC 3339 format.
pub struct DateTime(pub Timestamp);

#[Scalar]
impl ScalarType for DateTime {
    fn parse(value: Value) -> InputValueResult<Self> {
        match &value {
            Value::String(text) => Ok(Self(text.parse()?)),
            _ => Err(InputValueError::expected_type(value)),
        }
    }

    fn to_value(&self) -> Value {
        Value::String(self.0.to_string())
    }
}

pub struct ProductNode(pub Product);

#[Object(name = "Product")]
impl ProductNode {
    async fn id(&self) -> Uuid {
        self.0.id
    }
    async fn name(&self) -> &str {
        &self.0.name
    }
    async fn description(&self) -> Option<&str> {
        self.0.description.as_deref()
    }
    async fn price(&self) -> Money {
        Money(self.0.price.clone())
    }
    async fn image_url(&self) -> Option<&str> {
        self.0.image_url.as_deref()
    }
    async fn is_active(&self) -> bool {
        self.0.is_active
    }
}

/// The product and the author must be loaded.
pub struct ReviewNode(pub Review);

#[Object(name = "Review")]
impl ReviewNode {
    async fn id(&self) -> Uuid {
        self.0.id
    }
    async fn title(&self) -> &str {
        &self.0.title
    }
    async fn comment(&self) -> &str {
        &self.0.comment
    }
    async fn product(&self) -> ProductNode {
        ProductNode((*self.0.product).clone())
    }
    async fn author_display_name(&self) -> &str {
        self.0.user.display_name()
    }
}

pub struct CustomerNode(pub Customer);

#[Object(name = "Customer")]
impl CustomerNode {
    async fn id(&self) -> Uuid {
        self.0.id
    }
    async fn name(&self) -> &str {
        &self.0.name
    }
    async fn email(&self) -> Option<&str> {
        self.0.email.as_deref()
    }
    async fn phone_number(&self) -> Option<&str> {
        self.0.phone_number.as_deref()
    }
}

/// The customer and the items must be loaded.
pub struct OrderNode(pub Order);

#[Object(name = "Order")]
impl OrderNode {
    async fn id(&self) -> Uuid {
        self.0.id
    }
    async fn status(&self) -> OrderStatus {
        self.0.status
    }
    async fn created_at(&self) -> DateTime {
        DateTime(self.0.created_at)
    }
    async fn customer(&self) -> CustomerNode {
        CustomerNode((*self.0.customer).clone())
    }
    async fn order_items(&self) -> Vec<OrderItemNode> {
        self.0.items.iter().map(OrderItemNode::from).collect()
    }
}

#[derive(SimpleObject)]
#[graphql(name = "OrderItem")]
pub struct OrderItemNode {
    product_id: Uuid,
    product_name: String,
    price: Money,
    quantity: i32,
}

impl From<&OrderItem> for OrderItemNode {
    fn from(item: &OrderItem) -> Self {
        Self {
            product_id: item.product_id,
            product_name: item.product_name.clone(),
            price: Money(item.price.clone()),
            quantity: item.quantity,
        }
    }
}

/// One line of a past order, with the review the user wrote for its product.
#[derive(SimpleObject)]
pub struct OrderHistoryRow {
    order_id: Uuid,
    order_created_at: DateTime,
    order_status: OrderStatus,
    product_id: Uuid,
    product_name: String,
    price: Money,
    quantity: i32,
    review_id: Option<Uuid>,
    review_title: Option<String>,
    review_comment: Option<String>,
}

impl OrderHistoryRow {
    pub fn list(summary: OrderSummary) -> Vec<Self> {
        let OrderSummary { order, lines, .. } = summary;

        lines.into_iter().map(|line| Self::new(&order, line)).collect()
    }

    fn new(order: &Order, line: OrderLine) -> Self {
        let review = line.reviews.into_iter().next();

        Self {
            order_id: order.id,
            order_created_at: DateTime(order.created_at),
            order_status: order.status,
            product_id: line.item.product_id,
            product_name: line.item.product_name,
            price: Money(line.item.price),
            quantity: line.item.quantity,
            review_id: review.as_ref().map(|review| review.id),
            review_title: review.as_ref().map(|review| review.title.clone()),
            review_comment: review.map(|review| review.comment),
        }
    }
}
