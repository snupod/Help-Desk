use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Conversation, Ticket, User};

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let mut tickets = Ticket::query();
    let mut conversations = Conversation::query();

    if !user.is_staff() {
        tickets = tickets.filter(Ticket::customer_id.eq(user.id));
        conversations = conversations.filter(Conversation::customer_id.eq(user.id));
    }

    let tickets_count = tickets.count().await?;
    let chats_count = conversations.count().await?;

    Ok(inertia::render(
        "Dashboard",
        props! { user => &user, tickets_count, chats_count },
    ))
}
