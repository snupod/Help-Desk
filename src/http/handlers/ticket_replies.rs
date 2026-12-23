use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Ticket, TicketEventKind, TicketPolicy, TicketReply, TicketStatus, User};
use crate::services::tickets as ticket_service;

#[laravel::input]
#[validate(authenticated)]
pub struct NewReply {
    #[validate(required, max_length(10000))]
    pub content: String,
    #[serde(default)]
    pub is_internal: bool,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut ticket: Ticket,
    Valid(input): Valid<NewReply>,
) -> laravel::Result<Redirect> {
    let user_ref: &User = &user;
    user_ref.authorize(TicketPolicy::view, &ticket).await?;

    if input.is_internal && !user.is_staff() {
        laravel::abort!(404);
    }

    create!(TicketReply {
        ticket_id: ticket.id,
        author_id: user.id,
        is_internal: input.is_internal,
        content: &input.content,
    })
    .await?;

    ticket_service::record_event(
        ticket.id,
        Some(user.id),
        TicketEventKind::Replied,
        None,
        Some(if input.is_internal {
            "Catatan internal"
        } else {
            "Balasan publik"
        }),
    )
    .await?;

    let old_status = ticket.status;
    let new_status = if old_status == TicketStatus::Open {
        TicketStatus::InProgress
    } else {
        old_status
    };

    update!(ticket { status: new_status }).await?;

    if old_status != ticket.status {
        ticket_service::record_event(
            ticket.id,
            Some(user.id),
            TicketEventKind::StatusChanged,
            Some(old_status.label()),
            Some(ticket.status.label()),
        )
        .await?;
    }

    crate::events::announce_ticket(&ticket).await;

    Ok(Redirect::back())
}
