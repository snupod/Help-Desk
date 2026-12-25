use std::collections::HashMap;

use laravel::config::Section;
use laravel::prelude::*;
use serde::Deserialize;

use crate::actions;
use crate::config::services::WhatsApp;
use crate::jobs::{NotifyDiscordTicket, SendWhatsAppMessage};
use crate::models::{ConversationStatus, IntegrationChannel, IntegrationLogStatus, IntegrationProvider};
use crate::services::{helpdesk, integration_logs};

/// Verifikasi webhook saat pendaftaran di Meta: kembalikan `hub.challenge` bila token cocok.
pub async fn show(config: Section<WhatsApp>, request: Request) -> laravel::Result<String> {
    let query: HashMap<String, String> =
        serde_urlencoded::from_str(request.uri().query().unwrap_or_default()).unwrap_or_default();

    let Some(expected) = config.verify_token.as_deref() else {
        laravel::abort!(503, "WhatsApp belum dikonfigurasi.");
    };

    if query.get("hub.mode").map(String::as_str) == Some("subscribe")
        && query.get("hub.verify_token").map(String::as_str) == Some(expected)
    {
        return Ok(query.get("hub.challenge").cloned().unwrap_or_default());
    }

    laravel::abort!(403, "Verifikasi webhook WhatsApp gagal.");
}

pub async fn store(request: Request) -> laravel::Result<&'static str> {
    let raw = crate::support::raw_body(&request);
    let value: serde_json::Value = request.json()?;
    let payload: WebhookPayload = serde_json::from_value(value).map_err(|_| laravel::abort(400))?;

    match process(payload).await {
        Ok(summary) => {
            integration_logs::record_quietly(
                integration_logs::LogEntry::inbound(IntegrationProvider::Whatsapp, "webhook", raw)
                    .status(IntegrationLogStatus::Processed),
            )
            .await;
            tracing::info!(summary, "webhook WhatsApp diproses");

            Ok("EVENT_RECEIVED")
        }
        Err(error) => {
            integration_logs::record_quietly(
                integration_logs::LogEntry::inbound(IntegrationProvider::Whatsapp, "webhook", raw)
                    .status(IntegrationLogStatus::Failed)
                    .error(error.to_string()),
            )
            .await;

            Err(error)
        }
    }
}

async fn process(payload: WebhookPayload) -> laravel::Result<String> {
    let mut message_count = 0usize;
    let mut status_count = 0usize;

    for entry in payload.entry {
        for change in entry.changes {
            let value = change.value;

            for status in value.statuses {
                status_count += 1;
                integration_logs::record_quietly(
                    integration_logs::LogEntry::inbound(
                        IntegrationProvider::Whatsapp,
                        "message_status",
                        format!("{} → {}", status.id, status.status),
                    )
                    .status(IntegrationLogStatus::Ignored)
                    .external_id(Some(&status.id)),
                )
                .await;
            }

            for message in value.messages {
                message_count += 1;

                let display_name = value
                    .contacts
                    .iter()
                    .find(|contact| contact.wa_id == message.from)
                    .and_then(|contact| contact.profile.as_ref())
                    .map(|profile| profile.name.clone())
                    .unwrap_or_else(|| format!("Pelanggan {}", message.from));

                process_message(message, display_name).await?;
            }
        }
    }

    Ok(format!("{message_count} pesan, {status_count} status"))
}

async fn process_message(message: IncomingMessage, display_name: String) -> laravel::Result<()> {
    let Some(content) = message.content() else {
        integration_logs::record_quietly(
            integration_logs::LogEntry::inbound(
                IntegrationProvider::Whatsapp,
                "unsupported_message",
                format!("tipe pesan: {}", message.kind),
            )
            .status(IntegrationLogStatus::Ignored)
            .external_id(Some(&message.id)),
        )
        .await;

        return Ok(());
    };

    let user = helpdesk::user_for_identity(IntegrationProvider::Whatsapp, &message.from, &display_name).await?;
    let conversation = helpdesk::conversation_for(&user, IntegrationChannel::Whatsapp, &message.from).await?;

    let stored = laravel::db::transaction(async |_tx| {
        let Some(stored) =
            helpdesk::record_customer_message(&conversation, &user.name, &content, Some(&message.id)).await?
        else {
            return Ok(None);
        };

        let reply = if helpdesk::is_ticket_request(&content) {
            let ticket = helpdesk::create_ticket(
                &user,
                IntegrationChannel::Whatsapp,
                &helpdesk::ticket_subject(&content),
                &content,
            )
            .await?;

            NotifyDiscordTicket { ticket_id: ticket.id }.dispatch().await?;

            Some(format!(
                "Tiket #{} sudah dibuat. Tim kami akan menindaklanjuti percakapan ini.",
                ticket.id
            ))
        } else if conversation.status == ConversationStatus::Bot {
            Some(actions::support::bot_reply(&content))
        } else {
            None
        };

        if let Some(reply) = reply {
            let bot_message = actions::support::reply_as_bot(&conversation, &reply).await?;

            SendWhatsAppMessage {
                message_id: bot_message.id,
            }
            .dispatch()
            .await?;
        }

        Ok(Some(stored))
    })
    .await?;

    let Some(_stored) = stored else {
        integration_logs::record_quietly(
            integration_logs::LogEntry::inbound(IntegrationProvider::Whatsapp, "duplicate_message", &content)
                .status(IntegrationLogStatus::Ignored)
                .external_id(Some(&message.id))
                .conversation(conversation.id),
        )
        .await;

        return Ok(());
    };

    integration_logs::record_quietly(
        integration_logs::LogEntry::inbound(IntegrationProvider::Whatsapp, "message", &content)
            .status(IntegrationLogStatus::Processed)
            .external_id(Some(&message.id))
            .conversation(conversation.id),
    )
    .await;

    Ok(())
}

#[derive(Deserialize)]
struct WebhookPayload {
    #[serde(default)]
    entry: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    #[serde(default)]
    changes: Vec<Change>,
}

#[derive(Deserialize)]
struct Change {
    #[serde(default)]
    value: ChangeValue,
}

#[derive(Deserialize, Default)]
struct ChangeValue {
    #[serde(default)]
    contacts: Vec<Contact>,
    #[serde(default)]
    messages: Vec<IncomingMessage>,
    #[serde(default)]
    statuses: Vec<MessageStatus>,
}

#[derive(Deserialize)]
struct Contact {
    wa_id: String,
    #[serde(default)]
    profile: Option<Profile>,
}

#[derive(Deserialize)]
struct Profile {
    #[serde(default)]
    name: String,
}

#[derive(Deserialize)]
struct IncomingMessage {
    from: String,
    id: String,
    #[serde(rename = "type", default)]
    kind: String,
    #[serde(default)]
    text: Option<Text>,
    #[serde(default)]
    button: Option<Button>,
    #[serde(default)]
    interactive: Option<Interactive>,
}

impl IncomingMessage {
    fn content(&self) -> Option<String> {
        if let Some(text) = &self.text {
            return Some(text.body.clone());
        }

        if let Some(button) = &self.button {
            return Some(button.text.clone());
        }

        if let Some(interactive) = &self.interactive {
            if let Some(reply) = &interactive.button_reply {
                return Some(reply.title.clone());
            }

            if let Some(reply) = &interactive.list_reply {
                return Some(reply.title.clone());
            }
        }

        None
    }
}

#[derive(Deserialize)]
struct Text {
    body: String,
}

#[derive(Deserialize)]
struct Button {
    text: String,
}

#[derive(Deserialize)]
struct Interactive {
    #[serde(default)]
    button_reply: Option<Reply>,
    #[serde(default)]
    list_reply: Option<Reply>,
}

#[derive(Deserialize)]
struct Reply {
    title: String,
}

#[derive(Deserialize)]
struct MessageStatus {
    id: String,
    status: String,
}
