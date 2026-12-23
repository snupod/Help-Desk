use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("canned_responses", |table| {
            table.id();
            table.string("title");
            table.text("body");
            table
                .foreign_id("created_by")
                .nullable()
                .references("users")
                .null_on_delete();
            table.timestamps();
        })
        .await
}
