use laravel::http::sse::{Event, EventStream};
use laravel::prelude::*;
use laravel::task;
use serde_json::json;

use crate::models::{Conversation, ConversationPolicy, Message, User};

pub async fn show(
    Authenticated(user): Authenticated<User>,
    conversation: Conversation,
) -> laravel::Result<EventStream> {
    let user_ref: &User = &user;
    user_ref.authorize(ConversationPolicy::view, &conversation).await?;

    let conversation_id = conversation.id;

    Ok(EventStream::channel(async move |sender| {
        sender.send(Event::new("ready", Json(json!({ "ok": true })))).await?;

        let mut last_id = 0u64;

        loop {
            let messages = Message::query()
                .filter(Message::conversation_id.eq(conversation_id) & Message::id.gt(last_id))
                .order_by(Message::id)
                .get()
                .await?;

            for message in &messages {
                last_id = message.id;
                sender.send(Event::new("message", Json(json!(message)))).await?;
            }

            task::sleep(1.seconds()).await;
        }
    }))
}
