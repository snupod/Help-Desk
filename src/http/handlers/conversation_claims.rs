use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Conversation, ConversationPolicy, ConversationStatus, User};

pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut conversation: Conversation,
) -> laravel::Result<Redirect> {
    let user_ref: &User = &user;
    user_ref.authorize(ConversationPolicy::claim, &conversation).await?;

    if conversation.status == ConversationStatus::Closed {
        laravel::abort!(422, "Percakapan sudah ditutup.");
    }

    update!(conversation {
        agent_id: user.id,
        status: ConversationStatus::Active,
    })
    .await?;

    Ok(Redirect::back())
}
