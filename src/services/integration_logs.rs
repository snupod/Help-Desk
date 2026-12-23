use laravel::model::create;

use crate::models::{IntegrationDirection, IntegrationLog, IntegrationLogStatus, IntegrationProvider};

const MAX_PAYLOAD_CHARS: usize = 8_000;

pub struct LogEntry {
    pub provider: IntegrationProvider,
    pub direction: IntegrationDirection,
    pub event: String,
    pub status: IntegrationLogStatus,
    pub external_id: Option<String>,
    pub conversation_id: Option<u64>,
    pub ticket_id: Option<u64>,
    pub payload: Option<String>,
    pub error: Option<String>,
}

impl LogEntry {
    pub fn inbound(provider: IntegrationProvider, event: impl Into<String>, payload: impl Into<String>) -> Self {
        Self {
            provider,
            direction: IntegrationDirection::Inbound,
            event: event.into(),
            status: IntegrationLogStatus::Received,
            external_id: None,
            conversation_id: None,
            ticket_id: None,
            payload: Some(payload.into()),
            error: None,
        }
    }

    pub fn outbound(provider: IntegrationProvider, event: impl Into<String>, payload: impl Into<String>) -> Self {
        Self {
            provider,
            direction: IntegrationDirection::Outbound,
            event: event.into(),
            status: IntegrationLogStatus::Received,
            external_id: None,
            conversation_id: None,
            ticket_id: None,
            payload: Some(payload.into()),
            error: None,
        }
    }

    pub fn status(mut self, status: IntegrationLogStatus) -> Self {
        self.status = status;
        self
    }

    pub fn external_id(mut self, external_id: Option<&str>) -> Self {
        self.external_id = external_id.map(str::to_owned);
        self
    }

    pub fn conversation(mut self, conversation_id: u64) -> Self {
        self.conversation_id = Some(conversation_id);
        self
    }

    pub fn ticket(mut self, ticket_id: u64) -> Self {
        self.ticket_id = Some(ticket_id);
        self
    }

    pub fn error(mut self, error: impl Into<String>) -> Self {
        self.error = Some(error.into());
        self
    }

    pub fn from_result(mut self, result: &laravel::Result<()>) -> Self {
        match result {
            Ok(()) => self.status = IntegrationLogStatus::Sent,
            Err(error) => {
                self.status = IntegrationLogStatus::Failed;
                self.error = Some(error.to_string());
            }
        }

        self
    }
}

pub async fn record(entry: LogEntry) -> laravel::Result<()> {
    create!(IntegrationLog {
        provider: entry.provider,
        direction: entry.direction,
        event: entry.event,
        status: entry.status,
        external_id: entry.external_id,
        conversation_id: entry.conversation_id,
        ticket_id: entry.ticket_id,
        payload: entry.payload.map(|payload| truncate(&payload, MAX_PAYLOAD_CHARS)),
        error: entry.error,
    })
    .await?;

    Ok(())
}

/// Catat log tanpa menggagalkan alur utama bila penulisan log sendiri gagal.
pub async fn record_quietly(entry: LogEntry) {
    if let Err(error) = record(entry).await {
        tracing::warn!(%error, "gagal menulis integration log");
    }
}

fn truncate(value: &str, max: usize) -> String {
    if value.chars().count() <= max {
        return value.to_string();
    }

    value.chars().take(max).collect()
}
