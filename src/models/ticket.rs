use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{IntegrationChannel, Tag, User};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Priority {
    Low,
    #[default]
    Medium,
    High,
}

impl Priority {
    pub fn label(self) -> &'static str {
        match self {
            Self::Low => "Rendah",
            Self::Medium => "Sedang",
            Self::High => "Tinggi",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TicketStatus {
    #[default]
    Open,
    InProgress,
    Resolved,
    Closed,
}

impl TicketStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Open => "Terbuka",
            Self::InProgress => "Diproses",
            Self::Resolved => "Selesai",
            Self::Closed => "Ditutup",
        }
    }
}

#[model]
pub struct Ticket {
    pub id: u64,
    pub customer_id: u64,
    pub agent_id: Option<u64>,
    pub subject: String,
    pub description: String,
    #[default]
    pub category: String,
    #[default]
    pub priority: Priority,
    #[default]
    pub status: TicketStatus,
    #[default]
    pub channel: IntegrationChannel,
    pub rating: Option<i64>,
    pub sla_warned_at: Option<Timestamp>,
    pub sla_breached_at: Option<Timestamp>,
    pub resolved_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub customer: BelongsTo<User>,
    #[belongs_to]
    pub agent: BelongsTo<Option<User>>,
    #[belongs_to_many]
    pub tags: BelongsToMany<Tag>,
}

impl Ticket {
    pub fn is_visible_to(&self, user: &User) -> bool {
        self.customer_id == user.id || user.is_staff()
    }

    pub fn is_open(&self) -> bool {
        matches!(self.status, TicketStatus::Open | TicketStatus::InProgress)
    }

    /// Batas peringatan SLA: 75% dari tenggat, dibulatkan ke jam bulat.
    pub fn sla_warn_at(&self) -> Timestamp {
        match self.priority {
            Priority::High => self.created_at.plus(3.hours()),
            Priority::Medium => self.created_at.plus(20.hours()),
            Priority::Low => self.created_at.plus(60.hours()),
        }
    }

    /// Tenggat penyelesaian SLA menurut prioritas.
    pub fn sla_due_at(&self) -> Timestamp {
        match self.priority {
            Priority::High => self.created_at.plus(4.hours()),
            Priority::Medium => self.created_at.plus(24.hours()),
            Priority::Low => self.created_at.plus(72.hours()),
        }
    }
}

pub struct TicketPolicy;

#[policy]
impl TicketPolicy {
    pub fn view(user: &User, ticket: &Ticket) -> Access {
        if ticket.is_visible_to(user) {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }

    pub fn update(user: &User, _ticket: &Ticket) -> Access {
        if user.is_staff() {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }

    pub fn rate(user: &User, ticket: &Ticket) -> Access {
        let finished = matches!(ticket.status, TicketStatus::Resolved | TicketStatus::Closed);

        if ticket.customer_id == user.id && finished {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

#[factory(Ticket)]
pub struct TicketFactory;

impl TicketFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Ticket> {
        let _ = fake;

        create!(Ticket {
            customer: User::factory(),
            subject: "Masalah contoh",
            description: "Deskripsi masalah contoh.",
        })
    }
}
