use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Ticket, TicketEventKind, TicketPolicy, User};
use crate::services::tickets;

#[laravel::input]
#[validate(authenticated)]
pub struct NewRating {
    #[validate(required, min_value(1), max_value(5))]
    pub rating: i64,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut ticket: Ticket,
    Valid(input): Valid<NewRating>,
) -> laravel::Result<Redirect> {
    let user_ref: &User = &user;
    user_ref.authorize(TicketPolicy::rate, &ticket).await?;

    let old = ticket.rating.map(|rating| rating.to_string());

    update!(ticket { rating: input.rating }).await?;

    let new = input.rating.to_string();
    tickets::record_event(
        ticket.id,
        Some(user.id),
        TicketEventKind::Rated,
        old.as_deref(),
        Some(&new),
    )
    .await?;

    crate::events::announce_ticket(&ticket).await;

    Ok(Redirect::back())
}
