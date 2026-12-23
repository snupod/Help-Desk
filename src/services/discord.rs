use laravel::http::client;
use serde_json::json;

use crate::config::services::Discord as DiscordConfig;

const API: &str = "https://discord.com/api/v10";

pub async fn send_channel_message(channel_id: &str, content: &str) -> laravel::Result<()> {
    let config = laravel::config();
    let discord = config.section::<DiscordConfig>();

    let Some(token) = discord.bot_token.as_deref() else {
        laravel::abort!(503, "Bot Discord belum dikonfigurasi.");
    };

    client::post(format!("{API}/channels/{channel_id}/messages"))
        .header("authorization", format!("Bot {token}"))
        .json(json!({ "content": truncate(content, 2_000) }))
        .ensure_successful()
        .await?;

    Ok(())
}

/// Kirim notifikasi ke incoming webhook; `false` bila webhook belum dikonfigurasi.
pub async fn notify_webhook(content: &str) -> laravel::Result<bool> {
    let config = laravel::config();
    let discord = config.section::<DiscordConfig>();

    let Some(url) = discord.webhook_url.as_deref() else {
        return Ok(false);
    };

    client::post(url)
        .json(json!({ "content": truncate(content, 2_000) }))
        .ensure_successful()
        .await?;

    Ok(true)
}

/// Definisi slash command yang didaftarkan ke Discord.
pub fn commands() -> serde_json::Value {
    json!([
        {
            "name": "tiket",
            "description": "Buat tiket dukungan baru",
            "options": [
                { "type": 3, "name": "subjek", "description": "Ringkasan masalah", "required": true },
                { "type": 3, "name": "deskripsi", "description": "Detail masalah (opsional)" }
            ]
        },
        {
            "name": "status",
            "description": "Lihat status tiket",
            "options": [
                { "type": 4, "name": "tiket", "description": "Nomor tiket", "required": true }
            ]
        },
        {
            "name": "chat",
            "description": "Kirim pesan ke tim dukungan",
            "options": [
                { "type": 3, "name": "pesan", "description": "Isi pesan", "required": true }
            ]
        }
    ])
}

fn truncate(value: &str, max: usize) -> String {
    if value.chars().count() <= max {
        return value.to_string();
    }

    let mut truncated: String = value.chars().take(max.saturating_sub(1)).collect();
    truncated.push('…');
    truncated
}
