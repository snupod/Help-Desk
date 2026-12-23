use laravel::broadcast::Channels;
use laravel::prelude::*;

use crate::models::{Conversation, Ticket, User};

pub fn routes(channel: &mut Channels) {
    channel.private("conversations.{conversation}", conversation);
    channel.private("tickets.{ticket}", ticket);
    channel.private("users.{user}", user);
    channel.private("staff", staff);
}

async fn conversation(conversation: Conversation, user: Authenticated<User>) -> bool {
    conversation.is_visible_to(&user)
}

async fn ticket(ticket: Ticket, user: Authenticated<User>) -> bool {
    ticket.is_visible_to(&user)
}

async fn user(user: User, me: Authenticated<User>) -> bool {
    user.id == me.id || me.is_staff()
}

async fn staff(user: Authenticated<User>) -> bool {
    user.is_staff()
}
