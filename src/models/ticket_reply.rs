use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Ticket, User};

#[model]
pub struct TicketReply {
    pub id: u64,
    pub ticket_id: u64,
    pub author_id: Option<u64>,
    #[default]
    pub is_internal: bool,
    pub content: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub ticket: BelongsTo<Ticket>,
    #[belongs_to]
    pub author: BelongsTo<Option<User>>,
}
