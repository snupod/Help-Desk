use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Ticket, User};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TicketEventKind {
    #[default]
    Created,
    StatusChanged,
    PriorityChanged,
    Assigned,
    SlaWarning,
    SlaBreached,
    Rated,
    Replied,
}

impl TicketEventKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Created => "Tiket dibuat",
            Self::StatusChanged => "Status diubah",
            Self::PriorityChanged => "Prioritas diubah",
            Self::Assigned => "Agen ditugaskan",
            Self::SlaWarning => "Peringatan SLA",
            Self::SlaBreached => "SLA terlampaui",
            Self::Rated => "Diberi rating",
            Self::Replied => "Balasan ditambahkan",
        }
    }
}

#[model]
pub struct TicketEvent {
    pub id: u64,
    pub ticket_id: u64,
    pub actor_id: Option<u64>,
    pub kind: TicketEventKind,
    pub old_value: Option<String>,
    pub new_value: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub ticket: BelongsTo<Ticket>,
    #[belongs_to]
    pub actor: BelongsTo<Option<User>>,
}
