use laravel::http::sse::{Event, EventStream};
use laravel::prelude::*;
use laravel::task;
use serde_json::json;

use crate::models::{Conversation, ConversationPolicy, Message, User};

pub async fn show(
    Authenticated(user): Authenticated<User>,
    conversation: Conversation,
    request: Request,
) -> laravel::Result<EventStream> {
    let user_ref: &User = &user;
    user_ref.authorize(ConversationPolicy::view, &conversation).await?;

    let conversation_id = conversation.id;
    let initial_last_id = request
        .header("last-event-id")
        .and_then(|value| value.trim().parse::<u64>().ok())
        .or_else(|| {
            request.uri().query().and_then(|query| {
                query.split('&').find_map(|pair| {
                    let (key, val) = pair.split_once('=')?;
                    (key == "after_id").then(|| val.parse::<u64>().ok()).flatten()
                })
            })
        })
        .unwrap_or(0);

    Ok(EventStream::channel(async move |sender| {
        sender.send(Event::new("ready", Json(json!({ "ok": true })))).await?;

        let mut last_id = initial_last_id;

        loop {
            let messages = Message::query()
                .filter(Message::conversation_id.eq(conversation_id) & Message::id.gt(last_id))
                .order_by(Message::id)
                .get()
                .await?;

            for message in &messages {
                last_id = message.id;
                sender
                    .send(Event::new("message", Json(json!(message))).id(message.id.to_string()))
                    .await?;
            }

            task::sleep(1.seconds()).await;
        }
    }))
}
