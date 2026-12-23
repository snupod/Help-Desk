use app::jobs::{NotifyDiscordTicket, SendDiscordMessage, SendWhatsAppMessage};
use app::models::{Conversation, IntegrationChannel, Message, Role, SenderType, User};
use ed25519_dalek::{Signer, SigningKey};
use hmac::{Hmac, Mac};
use laravel::broadcast;
use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

const WHATSAPP_SECRET: &str = "app-secret";
const DISCORD_TIMESTAMP: &str = "1700000000";

fn whatsapp_app() -> Application {
    app::testing::configure()
        .with_envs([
            ("WHATSAPP_VERIFY_TOKEN", "verify-me"),
            ("WHATSAPP_APP_SECRET", WHATSAPP_SECRET),
            ("WHATSAPP_ACCESS_TOKEN", "access-token"),
            ("WHATSAPP_PHONE_NUMBER_ID", "123456"),
        ])
        .create()
}

fn signing_key() -> SigningKey {
    SigningKey::from_bytes(&[7u8; 32])
}

fn discord_app() -> Application {
    let public_key = hex::encode(signing_key().verifying_key().to_bytes());

    app::testing::configure()
        .with_env("DISCORD_PUBLIC_KEY", public_key.as_str())
        .create()
}

fn whatsapp_signature(payload: &str) -> String {
    let mut mac = HmacSha256::new_from_slice(WHATSAPP_SECRET.as_bytes()).unwrap();
    mac.update(payload.as_bytes());

    hex::encode(mac.finalize().into_bytes())
}

fn discord_signature(payload: &str) -> String {
    let message = format!("{DISCORD_TIMESTAMP}{payload}");

    hex::encode(signing_key().sign(message.as_bytes()).to_bytes())
}

fn whatsapp_payload(message_id: &str, body: &str) -> String {
    serde_json::to_string(&json!({
        "object": "whatsapp_business_account",
        "entry": [{
            "id": "waba-1",
            "changes": [{
                "field": "messages",
                "value": {
                    "messaging_product": "whatsapp",
                    "contacts": [{ "wa_id": "628111222", "profile": { "name": "Budi" } }],
                    "messages": [{
                        "from": "628111222",
                        "id": message_id,
                        "timestamp": "1700000000",
                        "type": "text",
                        "text": { "body": body }
                    }]
                }
            }]
        }]
    }))
    .unwrap()
}

#[laravel::test(app = whatsapp_app)]
async fn whatsapp_webhook_verification_returns_the_challenge(app: Application) {
    app.get("/webhooks/whatsapp?hub.mode=subscribe&hub.verify_token=verify-me&hub.challenge=challenge-123")
        .await
        .assert_ok()
        .assert_see("challenge-123");
}

#[laravel::test(app = whatsapp_app)]
async fn whatsapp_webhook_verification_rejects_a_wrong_token(app: Application) {
    app.get("/webhooks/whatsapp?hub.mode=subscribe&hub.verify_token=salah&hub.challenge=x")
        .await
        .assert_forbidden();
}

#[laravel::test(app = whatsapp_app)]
async fn whatsapp_webhook_rejects_an_invalid_signature(app: Application) {
    app.post("/webhooks/whatsapp")
        .header("content-type", "application/json")
        .header("x-hub-signature-256", "sha256=deadbeef")
        .body("{}")
        .await
        .assert_unauthorized();
}

#[laravel::test(app = whatsapp_app)]
async fn whatsapp_message_creates_a_conversation_and_bot_reply(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let payload = whatsapp_payload("wamid.1", "Halo, jam berapa buka?");

    app.post("/webhooks/whatsapp")
        .header("content-type", "application/json")
        .header(
            "x-hub-signature-256",
            format!("sha256={}", whatsapp_signature(&payload)),
        )
        .body(payload)
        .await
        .assert_ok()
        .assert_see("EVENT_RECEIVED");

    app.assert_database_has(
        "messages",
        json!({ "external_id": "wamid.1", "sender_type": "customer" }),
    )
    .await;
    app.assert_database_has("messages", json!({ "sender_type": "bot" }))
        .await;
    app.assert_database_has(
        "conversations",
        json!({ "channel": "whatsapp", "external_id": "628111222" }),
    )
    .await;
    app.assert_database_has(
        "integration_logs",
        json!({ "provider": "whatsapp", "event": "message", "status": "processed" }),
    )
    .await;

    queue.assert_pushed::<SendWhatsAppMessage>();

    Ok(())
}

#[laravel::test(app = whatsapp_app)]
async fn whatsapp_retries_do_not_duplicate_messages(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let payload = whatsapp_payload("wamid.dup", "Halo");

    for _ in 0..2 {
        app.post("/webhooks/whatsapp")
            .header("content-type", "application/json")
            .header(
                "x-hub-signature-256",
                format!("sha256={}", whatsapp_signature(&payload)),
            )
            .body(payload.clone())
            .await
            .assert_ok();
    }

    queue.assert_pushed_times::<SendWhatsAppMessage>(1);
    app.assert_database_count("messages", 2).await;
    app.assert_database_has("integration_logs", json!({ "event": "duplicate_message" }))
        .await;

    Ok(())
}

#[laravel::test(app = discord_app)]
async fn discord_ping_is_answered(app: Application) {
    let payload = r#"{"type":1}"#;

    app.post("/webhooks/discord")
        .header("content-type", "application/json")
        .header("x-signature-ed25519", discord_signature(payload))
        .header("x-signature-timestamp", DISCORD_TIMESTAMP)
        .body(payload)
        .await
        .assert_ok()
        .assert_json(json!({ "type": 1 }));
}

#[laravel::test(app = discord_app)]
async fn discord_rejects_an_invalid_signature(app: Application) {
    app.post("/webhooks/discord")
        .header("content-type", "application/json")
        .header("x-signature-ed25519", discord_signature(r#"{"type":2}"#))
        .header("x-signature-timestamp", DISCORD_TIMESTAMP)
        .body(r#"{"type":1}"#)
        .await
        .assert_unauthorized();
}

#[laravel::test(app = discord_app)]
async fn discord_ticket_command_creates_a_ticket(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let payload = serde_json::to_string(&json!({
        "type": 2,
        "data": {
            "name": "tiket",
            "options": [{ "name": "subjek", "type": 3, "value": "Printer macet" }]
        },
        "member": {
            "user": { "id": "999888", "username": "budi", "global_name": "Budi" }
        }
    }))
    .unwrap();

    app.post("/webhooks/discord")
        .header("content-type", "application/json")
        .header("x-signature-ed25519", discord_signature(&payload))
        .header("x-signature-timestamp", DISCORD_TIMESTAMP)
        .body(payload)
        .await
        .assert_ok()
        .assert_json(json!({ "type": 4 }));

    app.assert_database_has("tickets", json!({ "subject": "Printer macet", "channel": "discord" }))
        .await;
    app.assert_database_has(
        "integration_identities",
        json!({ "provider": "discord", "external_id": "999888" }),
    )
    .await;
    app.assert_database_has("integration_logs", json!({ "provider": "discord", "event": "tiket" }))
        .await;

    queue.assert_pushed::<NotifyDiscordTicket>();

    Ok(())
}

#[laravel::test(app = discord_app)]
async fn discord_chat_command_opens_a_conversation(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let payload = serde_json::to_string(&json!({
        "type": 2,
        "channel_id": "555666",
        "data": {
            "name": "chat",
            "options": [{ "name": "pesan", "type": 3, "value": "Halo, saya butuh bantuan" }]
        },
        "member": {
            "user": { "id": "777888", "username": "sari" }
        }
    }))
    .unwrap();

    app.post("/webhooks/discord")
        .header("content-type", "application/json")
        .header("x-signature-ed25519", discord_signature(&payload))
        .header("x-signature-timestamp", DISCORD_TIMESTAMP)
        .body(payload)
        .await
        .assert_ok()
        .assert_json(json!({ "type": 4 }));

    app.assert_database_has(
        "conversations",
        json!({ "channel": "discord", "external_id": "555666" }),
    )
    .await;
    app.assert_database_has("messages", json!({ "sender_type": "customer" }))
        .await;
    app.assert_database_has("messages", json!({ "sender_type": "bot" }))
        .await;

    queue.assert_pushed::<SendDiscordMessage>();

    Ok(())
}

#[laravel::test]
async fn integrations_page_is_only_visible_to_staff(app: Application) -> laravel::Result<()> {
    let customer = User::factory().create().await?;
    let agent = create!(User::factory() { role: Role::Agent }).await?;

    app.get("/integrations").acting_as(&customer).await.assert_not_found();

    app.get("/integrations")
        .acting_as(&agent)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Integrations/Index");

    Ok(())
}

#[laravel::test]
async fn new_messages_are_broadcast(_app: Application) -> laravel::Result<()> {
    let broadcasts = broadcast::fake();

    let customer = User::factory().create().await?;
    let conversation = create!(Conversation {
        customer_id: customer.id
    })
    .await?;
    let message = create!(Message {
        conversation_id: conversation.id,
        sender_type: SenderType::Bot,
        sender_name: "Chatbot",
        content: "Halo",
    })
    .await?;

    app::events::announce_message(&message, &conversation).await;

    broadcasts.assert_broadcasted::<app::events::MessageCreated>();

    Ok(())
}

#[laravel::test]
async fn agent_replies_on_whatsapp_conversations_are_mirrored(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let customer = User::factory().create().await?;
    let agent = create!(User::factory() { role: Role::Agent }).await?;

    let conversation = create!(Conversation {
        customer_id: customer.id,
        channel: IntegrationChannel::Whatsapp,
        external_id: Some("628111222".to_string()),
    })
    .await?;

    app.post(format!("/chat/{}/messages", conversation.id))
        .acting_as(&agent)
        .form([("content", "Halo, ada yang bisa dibantu?")])
        .await
        .assert_redirect();

    queue.assert_pushed::<SendWhatsAppMessage>();

    Ok(())
}
