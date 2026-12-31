use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("reviews", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("product_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("title").length(1000);
            table.string("comment").length(1000);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("search_logs", |table| {
            table.uuid("id").primary();
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.string("term").length(500);
            table.string("kind");
            table.integer("like_count");
            table.integer("semantic_count");
            table.double("top_distance").nullable();
            table.jsonb("matches");
            table.timestamp("created_at").index();
        })
        .await
}
