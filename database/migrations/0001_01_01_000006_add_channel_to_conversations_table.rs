use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("conversations", |table| {
            table.string("channel").default("web");
            table.string("external_id").nullable();

            table.index(["channel", "external_id"]);
        })
        .await
}
