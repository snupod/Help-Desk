use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Priority {
    Low,
    #[default]
    Medium,
    High,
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
    pub rating: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub customer: BelongsTo<User>,
    #[belongs_to]
    pub agent: BelongsTo<Option<User>>,
}

impl Ticket {
    pub fn is_visible_to(&self, user: &User) -> bool {
        self.customer_id == user.id || user.is_staff()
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
