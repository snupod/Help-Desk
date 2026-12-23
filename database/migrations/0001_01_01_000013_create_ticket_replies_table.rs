use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ticket_replies", |table| {
            table.id();
            table.foreign_id("ticket_id").constrained().cascade_on_delete();
            table.foreign_id("author_id").nullable().references("users").null_on_delete();
            table.boolean("is_internal").default(false);
            table.text("content");
            table.timestamps();

            table.index(["ticket_id", "created_at"]);
        })
        .await
}
