use async_graphql::{Context, Error, ErrorExtensions, InputObject, Object, SimpleObject, Union};
use laravel::model::create;
use laravel::str::Uuid;

use super::types::OrderItemNode;
use super::{internal, signed_in};
use crate::features::orders::commands::{self, Submission};
use crate::features::orders::events::{CancelReason, OrderError};
use crate::models::{OrderItem, Product, Review};

const MAX_REVIEW_TEXT: usize = 1000;

pub struct Mutation;

#[Object]
impl Mutation {
    /// Add one of a product to an order. Leave out `orderId` to start an order.
    async fn add_item_to_order(
        &self,
        ctx: &Context<'_>,
        input: AddItemToOrderInput,
    ) -> async_graphql::Result<AddItemToOrderPayload> {
        signed_in(ctx)?;
        let order = match input.order_id {
            Some(order_id) => commands::add_item(order_id, input.product_id).await,
            None => commands::start(input.product_id).await,
        };
        let order = order.map_err(refused)?;
        let items = OrderItem::query()
            .filter(OrderItem::order_id.eq(order.id))
            .order_by(OrderItem::created_at)
            .get()
            .await
            .map_err(internal)?;

        Ok(AddItemToOrderPayload {
            order_id: order.id,
            items: items.iter().map(OrderItemNode::from).collect(),
        })
    }

    async fn submit_order(
        &self,
        ctx: &Context<'_>,
        input: SubmitOrderInput,
    ) -> async_graphql::Result<SubmitOrderPayload> {
        let user = signed_in(ctx)?;

        Ok(match commands::submit(input.order_id, Some(user)).await {
            Ok(Submission::Submitted(order)) => OrderSubmitted { order_id: order.id }.into(),
            Ok(Submission::NeedsCustomer(order)) => NeedsCustomerInfo { order_id: order.id }.into(),
            Err(error) => match error.downcast_ref::<OrderError>() {
                Some(OrderError::NotFound) => OrderNotFound::from(OrderError::NotFound).into(),
                Some(refusal) => InvalidOrderStatus::from(*refusal).into(),
                None => OrderSubmitFailed {
                    reason: internal(error).message,
                }
                .into(),
            },
        })
    }

    async fn cancel_order(
        &self,
        ctx: &Context<'_>,
        input: CancelOrderInput,
    ) -> async_graphql::Result<CancelOrderPayload> {
        signed_in(ctx)?;

        Ok(match commands::cancel(input.order_id, CancelReason::Requested).await {
            Ok(order) => OrderCancelled { order_id: order.id }.into(),
            Err(error) => match error.downcast_ref::<OrderError>() {
                Some(OrderError::NotFound) => OrderNotFound::from(OrderError::NotFound).into(),
                Some(refusal) => InvalidOrderStatus::from(*refusal).into(),
                None => OrderCancelFailed {
                    reason: internal(error).message,
                }
                .into(),
            },
        })
    }

    async fn create_review(
        &self,
        ctx: &Context<'_>,
        input: CreateReviewInput,
    ) -> async_graphql::Result<CreateReviewPayload> {
        let user = signed_in(ctx)?;
        for (field, text) in [("title", &input.title), ("comment", &input.comment)] {
            if text.trim().is_empty() || text.chars().count() > MAX_REVIEW_TEXT {
                let reason = format!("The {field} must have between 1 and {MAX_REVIEW_TEXT} characters.");
                return Ok(ReviewSaveFailed { reason }.into());
            }
        }
        if Product::find(input.product_id).await.map_err(internal)?.is_none() {
            return Ok(ReviewProductNotFound {
                message: "Product not found.".to_owned(),
            }
            .into());
        }

        let saved = create!(Review {
            user: user,
            product_id: input.product_id,
            title: input.title,
            comment: input.comment,
        })
        .await;

        Ok(match saved {
            Ok(review) => ReviewCreated { review_id: review.id }.into(),
            Err(error) => ReviewSaveFailed {
                reason: internal(error).message,
            }
            .into(),
        })
    }
}

/// Tell the client why an order refused a change, and hide any other failure.
fn refused(error: laravel::Error) -> Error {
    let Some(refusal) = error.downcast_ref::<OrderError>() else {
        return internal(error);
    };
    let code = match refusal {
        OrderError::NotFound => "ORDER_NOT_FOUND",
        OrderError::ProductUnavailable => "PRODUCT_UNAVAILABLE",
        OrderError::NotPending => "ORDER_NOT_PENDING",
    };

    Error::new(refusal.to_string()).extend_with(|_, extensions| extensions.set("code", code))
}

#[derive(InputObject)]
struct AddItemToOrderInput {
    order_id: Option<Uuid>,
    product_id: Uuid,
}

#[derive(SimpleObject)]
struct AddItemToOrderPayload {
    order_id: Uuid,
    items: Vec<OrderItemNode>,
}

#[derive(InputObject)]
struct SubmitOrderInput {
    order_id: Uuid,
}

#[derive(Union)]
enum SubmitOrderPayload {
    Submitted(OrderSubmitted),
    NeedsCustomer(NeedsCustomerInfo),
    NotFound(OrderNotFound),
    InvalidStatus(InvalidOrderStatus),
    Failed(OrderSubmitFailed),
}

#[derive(InputObject)]
struct CancelOrderInput {
    order_id: Uuid,
}

#[derive(Union)]
enum CancelOrderPayload {
    Cancelled(OrderCancelled),
    NotFound(OrderNotFound),
    InvalidStatus(InvalidOrderStatus),
    Failed(OrderCancelFailed),
}

#[derive(SimpleObject)]
struct OrderSubmitted {
    order_id: Uuid,
}

#[derive(SimpleObject)]
struct NeedsCustomerInfo {
    order_id: Uuid,
}

#[derive(SimpleObject)]
struct OrderCancelled {
    order_id: Uuid,
}

#[derive(SimpleObject)]
struct OrderNotFound {
    message: String,
}

impl From<OrderError> for OrderNotFound {
    fn from(error: OrderError) -> Self {
        Self {
            message: error.to_string(),
        }
    }
}

#[derive(SimpleObject)]
struct InvalidOrderStatus {
    message: String,
}

impl From<OrderError> for InvalidOrderStatus {
    fn from(error: OrderError) -> Self {
        Self {
            message: error.to_string(),
        }
    }
}

#[derive(SimpleObject)]
struct OrderSubmitFailed {
    reason: String,
}

#[derive(SimpleObject)]
struct OrderCancelFailed {
    reason: String,
}

#[derive(InputObject)]
struct CreateReviewInput {
    product_id: Uuid,
    title: String,
    comment: String,
}

#[derive(Union)]
enum CreateReviewPayload {
    Created(ReviewCreated),
    ProductNotFound(ReviewProductNotFound),
    Failed(ReviewSaveFailed),
}

#[derive(SimpleObject)]
struct ReviewCreated {
    review_id: Uuid,
}

#[derive(SimpleObject)]
struct ReviewProductNotFound {
    message: String,
}

#[derive(SimpleObject)]
struct ReviewSaveFailed {
    reason: String,
}
