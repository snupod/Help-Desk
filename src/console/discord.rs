use laravel::console::{Console, command};
use laravel::http::client;

use crate::config::services::Discord;
use crate::services::discord;

/// Daftarkan slash command Discord (/tiket, /status) ke aplikasi.
#[command("discord:register")]
async fn register(console: &mut Console) -> laravel::Result<()> {
    let config = laravel::config();
    let discord_config = config.section::<Discord>();

    let (Some(application_id), Some(token)) = (
        discord_config.application_id.as_deref(),
        discord_config.bot_token.as_deref(),
    ) else {
        console.error("DISCORD_APPLICATION_ID dan DISCORD_BOT_TOKEN harus diisi lebih dulu.");
        return Ok(());
    };

    let response = client::put(format!(
        "https://discord.com/api/v10/applications/{application_id}/commands"
    ))
    .header("authorization", format!("Bot {token}"))
    .json(discord::commands())
    .ensure_successful()
    .await?;

    console.success(format!("Slash command Discord terdaftar (HTTP {}).", response.status()));

    Ok(())
}
