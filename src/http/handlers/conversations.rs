use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Conversation, ConversationPolicy, Message, User};

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let mut query = Conversation::query().latest(Conversation::created_at);

    if !user.is_staff() {
        query = query.filter(Conversation::customer_id.eq(user.id));
    }

    let conversations = query.get().await?;

    Ok(inertia::render("Chat/Index", props! { conversations }))
}

pub async fn store(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let conversation = create!(Conversation { customer_id: user.id }).await?;

    Ok(redirect!(show, &conversation))
}

pub async fn show(Authenticated(user): Authenticated<User>, conversation: Conversation) -> laravel::Result<Page> {
    let user: &User = &user;
    user.authorize(ConversationPolicy::view, &conversation).await?;

    let messages = Message::query()
        .filter(Message::conversation_id.eq(conversation.id))
        .order_by(Message::created_at)
        .order_by(Message::id)
        .get()
        .await?;

    Ok(inertia::render("Chat/Show", props! { conversation, messages }))
}
