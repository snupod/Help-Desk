use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Conversation, Ticket, TicketStatus, User};

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let mut recent_query = Ticket::query().latest(Ticket::updated_at).limit(5);
    let mut conversations = Conversation::query();

    if !user.is_staff() {
        recent_query = recent_query.filter(Ticket::customer_id.eq(user.id));
        conversations = conversations.filter(Conversation::customer_id.eq(user.id));
    }

    let recent_tickets = recent_query.get().await?;
    let chats_count = conversations.count().await?;

    let open_count = ticket_count(&user, Some(TicketStatus::Open)).await?;
    let in_progress_count = ticket_count(&user, Some(TicketStatus::InProgress)).await?;
    let resolved_count = ticket_count(&user, Some(TicketStatus::Resolved)).await?;
    let closed_count = ticket_count(&user, Some(TicketStatus::Closed)).await?;
    let tickets_count = open_count + in_progress_count + resolved_count + closed_count;

    let breached_count = {
        let mut query = Ticket::query().filter(
            Ticket::sla_breached_at.is_not_null()
                & (Ticket::status.eq(TicketStatus::Open) | Ticket::status.eq(TicketStatus::InProgress)),
        );

        if !user.is_staff() {
            query = query.filter(Ticket::customer_id.eq(user.id));
        }

        query.count().await?
    };

    Ok(inertia::render(
        "Dashboard",
        props! {
            user => &user,
            tickets_count,
            chats_count,
            open_count,
            in_progress_count,
            resolved_count,
            closed_count,
            breached_count,
            recent_tickets,
        },
    ))
}

async fn ticket_count(user: &User, status: Option<TicketStatus>) -> laravel::Result<u64> {
    let mut query = Ticket::query();

    if !user.is_staff() {
        query = query.filter(Ticket::customer_id.eq(user.id));
    }

    if let Some(status) = status {
        query = query.filter(Ticket::status.eq(status));
    }

    query.count().await
}
