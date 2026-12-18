use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Priority, Ticket, TicketPolicy, TicketStatus, User};

#[laravel::input(fills = Ticket)]
#[validate(authenticated)]
pub struct NewTicket {
    #[validate(required, max_length(255))]
    pub subject: String,
    #[validate(required)]
    pub description: String,
    #[validate(required, one_of(["Umum", "Teknis", "Penagihan", "Layanan"]))]
    pub category: String,
    #[validate(required)]
    pub priority: Priority,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateTicket {
    #[validate(required)]
    pub status: TicketStatus,
    #[validate(required)]
    pub priority: Priority,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let mut query = Ticket::query().latest(Ticket::created_at);

    if !user.is_staff() {
        query = query.filter(Ticket::customer_id.eq(user.id));
    }

    let tickets = query.get().await?;

    Ok(inertia::render("Tickets/Index", props! { tickets }))
}

pub async fn create() -> Page {
    inertia::render("Tickets/Create", props! {})
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewTicket>,
) -> laravel::Result<Redirect> {
    let ticket = create!(Ticket {
        customer_id: user.id,
        ..input
    })
    .await?;

    Ok(redirect!(show, &ticket))
}

pub async fn show(Authenticated(user): Authenticated<User>, ticket: Ticket) -> laravel::Result<Page> {
    let user: &User = &user;
    user.authorize(TicketPolicy::view, &ticket).await?;

    Ok(inertia::render("Tickets/Show", props! { ticket }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut ticket: Ticket,
    Valid(input): Valid<UpdateTicket>,
) -> laravel::Result<Redirect> {
    let user: &User = &user;
    user.authorize(TicketPolicy::update, &ticket).await?;

    update!(ticket {
        status: input.status,
        priority: input.priority,
    })
    .await?;

    Ok(redirect!(show, &ticket))
}
