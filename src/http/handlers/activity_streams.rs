use laravel::http::sse::{Event, EventStream};
use laravel::prelude::*;
use laravel::task;
use serde_json::json;

use crate::models::{Conversation, Ticket, User};

/// Kirim event `changed` setiap kali daftar tiket yang terlihat berubah.
pub async fn tickets(Authenticated(user): Authenticated<User>) -> laravel::Result<EventStream> {
    let customer_id = user.id;
    let is_staff = user.is_staff();

    Ok(EventStream::channel(async move |sender| {
        sender.send(Event::new("ready", Json(json!({ "ok": true })))).await?;

        let mut previous = String::new();

        loop {
            let (count, latest) = {
                let mut count_query = Ticket::query();
                let mut latest_query = Ticket::query().latest(Ticket::updated_at).latest(Ticket::id);

                if !is_staff {
                    count_query = count_query.filter(Ticket::customer_id.eq(customer_id));
                    latest_query = latest_query.filter(Ticket::customer_id.eq(customer_id));
                }

                (count_query.count().await?, latest_query.first().await?)
            };

            let fingerprint = match latest {
                Some(ticket) => format!("{count}:{}:{}", ticket.id, ticket.updated_at),
                None => format!("{count}:empty"),
            };

            if !previous.is_empty() && fingerprint != previous {
                sender
                    .send(Event::new("changed", Json(json!({ "list": "tickets" }))))
                    .await?;
            }

            previous = fingerprint;
            task::sleep(2.seconds()).await;
        }
    }))
}

/// Kirim event `changed` setiap kali daftar percakapan yang terlihat berubah.
pub async fn conversations(Authenticated(user): Authenticated<User>) -> laravel::Result<EventStream> {
    let customer_id = user.id;
    let is_staff = user.is_staff();

    Ok(EventStream::channel(async move |sender| {
        sender.send(Event::new("ready", Json(json!({ "ok": true })))).await?;

        let mut previous = String::new();

        loop {
            let latest = {
                let mut query = Conversation::query().latest(Conversation::updated_at);

                if !is_staff {
                    query = query.filter(Conversation::customer_id.eq(customer_id));
                }

                query.first().await?
            };

            let fingerprint = match latest {
                Some(conversation) => format!("{}:{}", conversation.id, conversation.updated_at),
                None => "empty".to_string(),
            };

            if !previous.is_empty() && fingerprint != previous {
                sender
                    .send(Event::new("changed", Json(json!({ "list": "conversations" }))))
                    .await?;
            }

            previous = fingerprint;
            task::sleep(2.seconds()).await;
        }
    }))
}
