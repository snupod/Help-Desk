use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Message, User};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ConversationStatus {
    #[default]
    Bot,
    Waiting,
    Active,
    Closed,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum IntegrationChannel {
    #[default]
    Web,
    Whatsapp,
    Discord,
}

#[model]
pub struct Conversation {
    pub id: u64,
    pub customer_id: u64,
    pub agent_id: Option<u64>,
    #[default]
    pub status: ConversationStatus,
    #[default]
    pub channel: IntegrationChannel,
    pub external_id: Option<String>,
    pub rating: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub customer: BelongsTo<User>,
    #[belongs_to]
    pub agent: BelongsTo<Option<User>>,
    #[has_many]
    pub messages: HasMany<Message>,
}

impl Conversation {
    pub fn is_visible_to(&self, user: &User) -> bool {
        self.customer_id == user.id || user.is_staff()
    }
}

pub struct ConversationPolicy;

#[policy]
impl ConversationPolicy {
    pub fn view(user: &User, conversation: &Conversation) -> Access {
        if conversation.is_visible_to(user) {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }

    pub fn reply(user: &User, conversation: &Conversation) -> Access {
        Self::view(user, conversation)
    }

    pub fn escalate(user: &User, conversation: &Conversation) -> Access {
        if conversation.customer_id == user.id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }

    pub fn claim(user: &User, _conversation: &Conversation) -> Access {
        if user.is_staff() {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

#[factory(Conversation)]
pub struct ConversationFactory;

impl ConversationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Conversation> {
        let _ = fake;

        create!(Conversation {
            customer: User::factory(),
        })
    }
}
