use laravel::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::actions;
use crate::jobs::{NotifyDiscordTicket, SendDiscordMessage};
use crate::models::{ConversationStatus, IntegrationChannel, IntegrationLogStatus, IntegrationProvider, Ticket};
use crate::services::{helpdesk, integration_logs};

pub async fn store(request: Request) -> laravel::Result<Json<Value>> {
    let raw = crate::support::raw_body(&request);
    let value: serde_json::Value = request.json()?;
    let interaction: Interaction = serde_json::from_value(value).map_err(|_| laravel::abort(400))?;
    let event = interaction.event_name();

    match respond(interaction).await {
        Ok(response) => {
            integration_logs::record_quietly(
                integration_logs::LogEntry::inbound(IntegrationProvider::Discord, event, raw)
                    .status(IntegrationLogStatus::Processed),
            )
            .await;

            Ok(Json(response))
        }
        Err(error) => {
            integration_logs::record_quietly(
                integration_logs::LogEntry::inbound(IntegrationProvider::Discord, event, raw)
                    .status(IntegrationLogStatus::Failed)
                    .error(error.to_string()),
            )
            .await;

            Err(error)
        }
    }
}

async fn respond(interaction: Interaction) -> laravel::Result<Value> {
    match interaction.kind {
        1 => Ok(json!({ "type": 1 })),
        2 => handle_command(interaction).await,
        _ => Ok(ephemeral("Interaksi tidak didukung.")),
    }
}

async fn handle_command(interaction: Interaction) -> laravel::Result<Value> {
    let data = interaction.data.unwrap_or_default();

    let Some(discord_user) = interaction
        .user
        .or_else(|| interaction.member.map(|member| member.user))
    else {
        return Ok(ephemeral("Pengguna Discord tidak dikenali."));
    };

    let user = helpdesk::user_for_identity(
        IntegrationProvider::Discord,
        &discord_user.id,
        &discord_user.display_name(),
    )
    .await?;

    match data.name.as_str() {
        "tiket" => {
            let subject = option(&data.options, "subjek")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .trim()
                .to_string();

            if subject.is_empty() {
                return Ok(ephemeral("Subjek tiket wajib diisi."));
            }

            let description = option(&data.options, "deskripsi")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|text| !text.is_empty())
                .map(str::to_owned)
                .unwrap_or_else(|| subject.clone());

            let ticket = helpdesk::create_ticket(&user, IntegrationChannel::Discord, &subject, &description).await?;

            NotifyDiscordTicket { ticket_id: ticket.id }.dispatch().await?;

            Ok(ephemeral(format!("Tiket #{} dibuat: {}", ticket.id, ticket.subject)))
        }
        "status" => {
            let id = option(&data.options, "tiket").and_then(|value| {
                value
                    .as_u64()
                    .or_else(|| value.as_str().and_then(|text| text.parse().ok()))
            });

            let Some(id) = id else {
                return Ok(ephemeral("Nomor tiket tidak valid."));
            };

            let Some(ticket) = Ticket::find(id).await? else {
                return Ok(ephemeral(format!("Tiket #{id} tidak ditemukan.")));
            };

            if ticket.customer_id != user.id && !user.is_staff() {
                return Ok(ephemeral(format!("Tiket #{id} tidak ditemukan.")));
            }

            Ok(ephemeral(format!(
                "Tiket #{} · {}\nStatus: {} · Prioritas: {}",
                ticket.id,
                ticket.subject,
                ticket.status.label(),
                ticket.priority.label(),
            )))
        }
        "chat" => {
            let Some(channel_id) = interaction.channel_id.as_deref() else {
                return Ok(ephemeral("Kanal Discord tidak dikenali."));
            };

            let content = option(&data.options, "pesan")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .trim();

            if content.is_empty() {
                return Ok(ephemeral("Pesan wajib diisi."));
            }

            let conversation = helpdesk::conversation_for(&user, IntegrationChannel::Discord, channel_id).await?;

            helpdesk::record_customer_message(&conversation, &user.name, content, None).await?;

            if conversation.status == ConversationStatus::Bot {
                let reply = actions::support::bot_reply(content);
                let bot_message = actions::support::reply_as_bot(&conversation, &reply).await?;

                SendDiscordMessage {
                    message_id: bot_message.id,
                }
                .dispatch()
                .await?;
            }

            Ok(ephemeral(format!(
                "Pesan masuk ke percakapan #{}. Agen akan membalas di kanal ini.",
                conversation.id
            )))
        }
        _ => Ok(ephemeral("Command tidak dikenal.")),
    }
}

fn option<'a>(options: &'a [CommandOption], name: &str) -> Option<&'a Value> {
    options
        .iter()
        .find(|option| option.name == name)
        .map(|option| &option.value)
}

fn ephemeral(content: impl Into<String>) -> Value {
    json!({
        "type": 4,
        "data": {
            "content": content.into(),
            "flags": 64,
        }
    })
}

#[derive(Deserialize)]
struct Interaction {
    #[serde(rename = "type")]
    kind: u8,
    #[serde(default)]
    data: Option<InteractionData>,
    #[serde(default)]
    member: Option<Member>,
    #[serde(default)]
    user: Option<DiscordUser>,
    #[serde(default)]
    channel_id: Option<String>,
}

impl Interaction {
    fn event_name(&self) -> String {
        if self.kind == 1 {
            return "ping".to_string();
        }

        self.data
            .as_ref()
            .map(|data| data.name.clone())
            .unwrap_or_else(|| "interaction".to_string())
    }
}

#[derive(Deserialize, Default)]
struct InteractionData {
    #[serde(default)]
    name: String,
    #[serde(default)]
    options: Vec<CommandOption>,
}

#[derive(Deserialize)]
struct CommandOption {
    name: String,
    #[serde(default)]
    value: Value,
}

#[derive(Deserialize)]
struct Member {
    user: DiscordUser,
}

#[derive(Deserialize)]
struct DiscordUser {
    id: String,
    #[serde(default)]
    username: String,
    #[serde(default)]
    global_name: Option<String>,
}

impl DiscordUser {
    fn display_name(&self) -> String {
        self.global_name
            .clone()
            .filter(|name| !name.trim().is_empty())
            .unwrap_or_else(|| self.username.clone())
    }
}
