use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("tickets", |table| {
            table.string("channel").default("web");
        })
        .await
}
