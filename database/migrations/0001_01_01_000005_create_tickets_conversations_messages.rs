use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tickets", |table| {
            table.id();
            table
                .foreign_id("customer_id")
                .references("users")
                .cascade_on_delete();
            table
                .foreign_id("agent_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.string("subject");
            table.text("description");
            table.string("category").default("Umum");
            table.string("priority").default("medium");
            table.string("status").default("open");
            table.integer("rating").nullable();
            table.timestamps();

            table.index(["customer_id", "status"]);
        })
        .await?;

    tx.schema()
        .create("conversations", |table| {
            table.id();
            table
                .foreign_id("customer_id")
                .references("users")
                .cascade_on_delete();
            table
                .foreign_id("agent_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.string("status").default("bot");
            table.integer("rating").nullable();
            table.timestamps();

            table.index(["customer_id", "status"]);
        })
        .await?;

    tx.schema()
        .create("messages", |table| {
            table.id();
            table
                .foreign_id("conversation_id")
                .constrained()
                .cascade_on_delete();
            table.string("sender_type");
            table.integer("sender_id").nullable();
            table.string("sender_name").nullable();
            table.text("content");
            table.timestamps();

            table.index("conversation_id");
        })
        .await
}
