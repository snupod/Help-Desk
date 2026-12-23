use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::Conversation;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SenderType {
    #[default]
    Customer,
    Agent,
    Bot,
    System,
}

#[model]
pub struct Message {
    pub id: u64,
    pub conversation_id: u64,
    pub sender_type: SenderType,
    pub sender_id: Option<u64>,
    pub sender_name: Option<String>,
    pub content: String,
    pub external_id: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub conversation: BelongsTo<Conversation>,
}

#[factory(Message)]
pub struct MessageFactory;

impl MessageFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Message> {
        let _ = fake;

        create!(Message {
            conversation: Conversation::factory(),
            sender_type: SenderType::Customer,
            sender_name: "Pelanggan",
            content: "Halo, saya butuh bantuan.",
        })
    }
}
