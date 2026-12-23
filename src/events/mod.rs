use laravel::event::Event;

use crate::models::{Conversation, Message, Priority, Ticket, TicketStatus};

#[derive(Event)]
pub struct ExampleEvent {
    pub id: u64,
}

#[derive(Event)]
#[event(broadcast(
    name = "MessageCreated",
    private = "conversations.{conversation_id}",
    private = "staff",
    private = "users.{customer_id}",
))]
pub struct MessageCreated {
    pub message: Message,
    pub conversation_id: u64,
    pub customer_id: u64,
}

#[derive(Event)]
#[event(broadcast(
    name = "TicketChanged",
    private = "tickets.{ticket_id}",
    private = "staff",
    private = "users.{customer_id}",
))]
pub struct TicketChanged {
    pub ticket_id: u64,
    pub customer_id: u64,
    pub subject: String,
    pub status: TicketStatus,
    pub priority: Priority,
}

/// Siarkan pesan baru; kegagalan broadcast tidak boleh menggagalkan alur utama.
pub async fn announce_message(message: &Message, conversation: &Conversation) {
    let event = MessageCreated {
        message: message.clone(),
        conversation_id: conversation.id,
        customer_id: conversation.customer_id,
    };

    if let Err(error) = event.dispatch().await {
        tracing::warn!(%error, "gagal menyiarkan pesan baru");
    }
}

/// Siarkan perubahan tiket; kegagalan broadcast tidak boleh menggagalkan alur utama.
pub async fn announce_ticket(ticket: &Ticket) {
    let event = TicketChanged {
        ticket_id: ticket.id,
        customer_id: ticket.customer_id,
        subject: ticket.subject.clone(),
        status: ticket.status,
        priority: ticket.priority,
    };

    if let Err(error) = event.dispatch().await {
        tracing::warn!(%error, "gagal menyiarkan perubahan tiket");
    }
}
