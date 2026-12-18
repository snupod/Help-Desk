use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Conversation, ConversationPolicy, ConversationStatus, Message, SenderType, User};

pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut conversation: Conversation,
) -> laravel::Result<Redirect> {
    let user_ref: &User = &user;
    user_ref.authorize(ConversationPolicy::escalate, &conversation).await?;

    if conversation.status == ConversationStatus::Bot {
        update!(conversation {
            status: ConversationStatus::Waiting,
        })
        .await?;

        create!(Message {
            conversation_id: conversation.id,
            sender_type: SenderType::System,
            sender_name: "Sistem",
            content: "Menghubungkan dengan agen\u{2026} mohon tunggu sebentar.",
        })
        .await?;
    }

    Ok(Redirect::back())
}
