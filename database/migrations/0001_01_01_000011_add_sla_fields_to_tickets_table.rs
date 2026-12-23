use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("tickets", |table| {
            table.timestamp("sla_warned_at").nullable();
            table.timestamp("sla_breached_at").nullable();
            table.timestamp("resolved_at").nullable();
        })
        .await
}
