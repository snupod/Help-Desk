use laravel::model::create;
use laravel::prelude::*;

use crate::actions;
use crate::jobs::{SendDiscordMessage, SendWhatsAppMessage};
use crate::models::{
    Conversation, ConversationPolicy, ConversationStatus, IntegrationChannel, Message, SenderType, User,
};

#[laravel::input]
#[validate(authenticated)]
pub struct NewMessage {
    #[validate(required, max_length(5000))]
    pub content: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    conversation: Conversation,
    Valid(input): Valid<NewMessage>,
) -> laravel::Result<Redirect> {
    let user_ref: &User = &user;
    user_ref.authorize(ConversationPolicy::reply, &conversation).await?;

    if conversation.status == ConversationStatus::Closed {
        laravel::abort!(422, "Percakapan sudah ditutup.");
    }

    let is_owner = conversation.customer_id == user.id;

    let message = create!(Message {
        conversation_id: conversation.id,
        sender_type: if is_owner {
            SenderType::Customer
        } else {
            SenderType::Agent
        },
        sender_id: user.id,
        sender_name: &user.name,
        content: &input.content,
    })
    .await?;

    crate::events::announce_message(&message, &conversation).await;

    mirror_to_channel(&conversation, message.id).await?;

    if is_owner && conversation.status == ConversationStatus::Bot {
        let reply = actions::support::bot_reply(&input.content);
        let bot_message = actions::support::reply_as_bot(&conversation, &reply).await?;

        mirror_to_channel(&conversation, bot_message.id).await?;
    }

    Ok(Redirect::back())
}

/// Pesan yang ditulis dari antarmuka web ikut dikirim ke kanal asal percakapan.
async fn mirror_to_channel(conversation: &Conversation, message_id: u64) -> laravel::Result<()> {
    match conversation.channel {
        IntegrationChannel::Whatsapp => {
            SendWhatsAppMessage { message_id }.dispatch().await?;
        }
        IntegrationChannel::Discord => {
            SendDiscordMessage { message_id }.dispatch().await?;
        }
        IntegrationChannel::Web => {}
    }

    Ok(())
}
