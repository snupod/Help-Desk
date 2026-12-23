use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tag_ticket", |table| {
            table.id();
            table.foreign_id("tag_id").constrained().cascade_on_delete();
            table.foreign_id("ticket_id").constrained().cascade_on_delete();

            table.unique(["tag_id", "ticket_id"]);
        })
        .await
}
