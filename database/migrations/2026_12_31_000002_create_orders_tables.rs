use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("customers", |table| {
            table.uuid("id").primary();
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.string("kind").default("guest");
            table.string("name").length(800).default("Guest");
            table.string("email").length(800).nullable();
            table.string("phone_number").length(800).nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("orders", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("customer_id").constrained().restrict_on_delete();
            table.string("status").default("pending");
            table.timestamps();
            table.index(["status", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("order_items", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("order_id").constrained().cascade_on_delete();
            table.foreign_uuid("product_id").constrained().restrict_on_delete();
            table.string("product_name").length(200);
            table.decimal("price", 12, 2);
            table.integer("quantity");
            table.timestamps();
            table.unique(["order_id", "product_id"]);
        })
        .await?;

    tx.schema()
        .create("order_events", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("order_id").constrained().cascade_on_delete();
            table.integer("version");
            table.jsonb("event");
            table.timestamp("created_at");
            table.unique(["order_id", "version"]);
        })
        .await
}
