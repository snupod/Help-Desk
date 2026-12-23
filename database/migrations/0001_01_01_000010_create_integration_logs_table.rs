use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("integration_logs", |table| {
            table.id();
            table.string("provider");
            table.string("direction");
            table.string("event");
            table.string("status");
            table.string("external_id").nullable();
            table
                .foreign_id("conversation_id")
                .nullable()
                .references("conversations")
                .null_on_delete();
            table.foreign_id("ticket_id").nullable().references("tickets").null_on_delete();
            table.long_text("payload").nullable();
            table.text("error").nullable();
            table.timestamps();

            table.index(["provider", "created_at"]);
        })
        .await
}
