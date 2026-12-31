use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().ensure_vector_extension().await?;

    tx.schema()
        .create("products", |table| {
            table.uuid("id").primary();
            table.string("name").length(200).unique();
            table.text("description").nullable();
            table.decimal("price", 12, 2);
            table.string("image_url").nullable();
            table.boolean("is_active").default(true);
            // nomic-embed-text returns 768 numbers. Another model needs a migration and a new backfill...
            table.vector("description_embedding", 768).nullable().index();
            table.timestamps();
        })
        .await
}
