use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ticket_events", |table| {
            table.id();
            table.foreign_id("ticket_id").constrained().cascade_on_delete();
            table
                .foreign_id("actor_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.string("kind");
            table.string("old_value").nullable();
            table.string("new_value").nullable();
            table.timestamps();

            table.index(["ticket_id", "created_at"]);
        })
        .await
}
