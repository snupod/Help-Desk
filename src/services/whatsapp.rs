use laravel::http::client;
use serde_json::json;

use crate::config::services::WhatsApp;

pub async fn send_text(to: &str, content: &str) -> laravel::Result<()> {
    let config = laravel::config();
    let whatsapp = config.section::<WhatsApp>();

    let (Some(token), Some(phone_number_id)) = (whatsapp.access_token.as_deref(), whatsapp.phone_number_id.as_deref())
    else {
        laravel::abort!(503, "WhatsApp belum dikonfigurasi.");
    };

    client::post(format!(
        "https://graph.facebook.com/{}/{phone_number_id}/messages",
        whatsapp.api_version
    ))
    .token(token)
    .json(json!({
        "messaging_product": "whatsapp",
        "recipient_type": "individual",
        "to": to,
        "type": "text",
        "text": { "preview_url": false, "body": content },
    }))
    .ensure_successful()
    .await?;

    Ok(())
}
