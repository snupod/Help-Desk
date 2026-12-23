use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{discord_webhooks, whatsapp_webhooks};
use crate::http::middleware::webhook_signatures::{verify_discord_signature, verify_whatsapp_signature};

pub fn routes(route: &mut Router) {
    route.get("/webhooks/whatsapp", whatsapp_webhooks::show);

    route
        .post("/webhooks/whatsapp", whatsapp_webhooks::store)
        .middleware((Throttle::per_minute(120), verify_whatsapp_signature));

    route
        .post("/webhooks/discord", discord_webhooks::store)
        .middleware((Throttle::per_minute(120), verify_discord_signature));
}
