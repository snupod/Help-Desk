use laravel::queue::{Queueable, job};

use crate::models::{Conversation, IntegrationChannel, IntegrationLogStatus, IntegrationProvider, Message, Ticket};
use crate::services::{discord, integration_logs, whatsapp};

#[derive(Queueable)]
pub struct SendWhatsAppMessage {
    pub message_id: u64,
}

#[job(tries = 3, backoff = [10.seconds(), 1.minutes()])]
impl SendWhatsAppMessage {
    async fn handle(self) -> laravel::Result<()> {
        let message = Message::find_or_fail(self.message_id).await?;
        let conversation = Conversation::find_or_fail(message.conversation_id).await?;

        if conversation.channel != IntegrationChannel::Whatsapp {
            return Ok(());
        }

        let Some(to) = conversation.external_id.as_deref() else {
            return Ok(());
        };

        let result = whatsapp::send_text(to, &message.content).await;

        integration_logs::record(
            integration_logs::LogEntry::outbound(IntegrationProvider::Whatsapp, "send_message", &message.content)
                .external_id(Some(to))
                .conversation(conversation.id)
                .from_result(&result),
        )
        .await?;

        result
    }
}

#[derive(Queueable)]
pub struct SendDiscordMessage {
    pub message_id: u64,
}

#[job(tries = 3, backoff = [10.seconds(), 1.minutes()])]
impl SendDiscordMessage {
    async fn handle(self) -> laravel::Result<()> {
        let message = Message::find_or_fail(self.message_id).await?;
        let conversation = Conversation::find_or_fail(message.conversation_id).await?;

        if conversation.channel != IntegrationChannel::Discord {
            return Ok(());
        }

        let Some(channel_id) = conversation.external_id.as_deref() else {
            return Ok(());
        };

        let result = discord::send_channel_message(channel_id, &message.content).await;

        integration_logs::record(
            integration_logs::LogEntry::outbound(IntegrationProvider::Discord, "send_message", &message.content)
                .external_id(Some(channel_id))
                .conversation(conversation.id)
                .from_result(&result),
        )
        .await?;

        result
    }
}

#[derive(Queueable)]
pub struct NotifyDiscordTicket {
    pub ticket_id: u64,
}

#[job(tries = 3, backoff = 10.seconds())]
impl NotifyDiscordTicket {
    async fn handle(self) -> laravel::Result<()> {
        let ticket = Ticket::find_or_fail(self.ticket_id).await?;
        let content = format!(
            "🎫 **Tiket #{}** · {}\nPrioritas: {} · Status: {}",
            ticket.id,
            ticket.subject,
            ticket.priority.label(),
            ticket.status.label(),
        );

        let result = discord::notify_webhook(&content).await;

        match result {
            Ok(false) => Ok(()),
            Ok(true) => {
                integration_logs::record(
                    integration_logs::LogEntry::outbound(IntegrationProvider::Discord, "ticket_notification", &content)
                        .ticket(ticket.id)
                        .status(IntegrationLogStatus::Sent),
                )
                .await
            }
            Err(error) => {
                integration_logs::record(
                    integration_logs::LogEntry::outbound(IntegrationProvider::Discord, "ticket_notification", &content)
                        .ticket(ticket.id)
                        .status(IntegrationLogStatus::Failed)
                        .error(error.to_string()),
                )
                .await?;

                Err(error)
            }
        }
    }
}

#[derive(Queueable)]
pub struct SendDiscordNotification {
    pub content: String,
}

#[job(tries = 3, backoff = 10.seconds())]
impl SendDiscordNotification {
    async fn handle(self) -> laravel::Result<()> {
        let result = discord::notify_webhook(&self.content).await;

        match result {
            Ok(false) => Ok(()),
            Ok(true) => {
                integration_logs::record(
                    integration_logs::LogEntry::outbound(IntegrationProvider::Discord, "notification", &self.content)
                        .status(IntegrationLogStatus::Sent),
                )
                .await
            }
            Err(error) => {
                integration_logs::record(
                    integration_logs::LogEntry::outbound(IntegrationProvider::Discord, "notification", &self.content)
                        .status(IntegrationLogStatus::Failed)
                        .error(error.to_string()),
                )
                .await?;

                Err(error)
            }
        }
    }
}
