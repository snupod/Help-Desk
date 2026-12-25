use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Tag, Ticket, TicketPolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewTag {
    #[validate(required, max_length(50))]
    pub name: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    ticket: Ticket,
    Valid(input): Valid<NewTag>,
) -> laravel::Result<Redirect> {
    let user_ref: &User = &user;
    user_ref.authorize(TicketPolicy::view, &ticket).await?;

    if !user.is_staff() {
        laravel::abort!(404);
    }

    let name = input.name.trim().to_lowercase();
    if name.is_empty() {
        return Ok(Redirect::back());
    }

    let tag = match Tag::query().filter(Tag::name.eq(&name)).first().await? {
        Some(tag) => tag,
        None => match create!(Tag { name: &name }).await {
            Ok(tag) => tag,
            Err(err) if laravel::db::is_unique_violation(&err) => {
                Tag::query().filter(Tag::name.eq(&name)).first_or_fail().await?
            }
            Err(err) => return Err(err),
        },
    };

    if ticket
        .tags()
        .query()
        .filter(Tag::id.eq(tag.id))
        .first()
        .await?
        .is_none()
        && let Err(err) = ticket.tags().attach(&tag).await
        && !laravel::db::is_unique_violation(&err)
    {
        return Err(err);
    }

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, ticket: Ticket, tag: Tag) -> laravel::Result<Redirect> {
    let user_ref: &User = &user;
    user_ref.authorize(TicketPolicy::view, &ticket).await?;

    if !user.is_staff() {
        laravel::abort!(404);
    }

    ticket.tags().detach(&tag).await?;

    Ok(Redirect::back())
}
