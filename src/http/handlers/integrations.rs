use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::config::services::{Discord, WhatsApp};
use crate::models::{IntegrationLog, User};

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    if !user.is_staff() {
        laravel::abort!(404);
    }

    let logs = IntegrationLog::query()
        .latest(IntegrationLog::id)
        .limit(100)
        .get()
        .await?;

    let whatsapp = laravel::config();
    let whatsapp = whatsapp.section::<WhatsApp>();
    let discord = laravel::config();
    let discord = discord.section::<Discord>();

    Ok(inertia::render(
        "Integrations/Index",
        props! {
            logs,
            whatsapp_webhook => whatsapp.can_receive(),
            whatsapp_sending => whatsapp.can_send(),
            discord_configured => discord.can_respond(),
            discord_notifications => discord.can_notify(),
            discord_bot => discord.can_send(),
        },
    ))
}
