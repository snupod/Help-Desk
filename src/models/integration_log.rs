use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::integration_identity::IntegrationProvider;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum IntegrationDirection {
    #[default]
    Inbound,
    Outbound,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum IntegrationLogStatus {
    #[default]
    Received,
    Processed,
    Ignored,
    Sent,
    Failed,
}

#[model]
pub struct IntegrationLog {
    pub id: u64,
    pub provider: IntegrationProvider,
    pub direction: IntegrationDirection,
    pub event: String,
    pub status: IntegrationLogStatus,
    pub external_id: Option<String>,
    pub conversation_id: Option<u64>,
    pub ticket_id: Option<u64>,
    pub payload: Option<String>,
    pub error: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
