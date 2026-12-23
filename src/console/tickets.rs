use laravel::console::{Console, command};

/// Periksa tenggat SLA tiket terbuka dan kirim peringatan/eskalasi.
#[command("tickets:sla-check")]
async fn sla_check(console: &mut Console) -> laravel::Result<()> {
    let result = crate::services::tickets::check_sla().await?;

    console.info(format!(
        "SLA: {} peringatan, {} pelanggaran.",
        result.warned, result.breached
    ));

    Ok(())
}
