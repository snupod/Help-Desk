use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum IntegrationProvider {
    #[default]
    Whatsapp,
    Discord,
}

impl IntegrationProvider {
    pub fn label(self) -> &'static str {
        match self {
            Self::Whatsapp => "WhatsApp",
            Self::Discord => "Discord",
        }
    }
}

#[model]
pub struct IntegrationIdentity {
    pub id: u64,
    pub provider: IntegrationProvider,
    pub external_id: String,
    pub user_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}
