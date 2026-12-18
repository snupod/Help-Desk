use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Conversation, ConversationPolicy, ConversationStatus, Message, SenderType, User};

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

    let is_owner = conversation.customer_id == user.id;

    create!(Message {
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

    if is_owner && conversation.status == ConversationStatus::Bot {
        let reply = bot_reply(&input.content);

        create!(Message {
            conversation_id: conversation.id,
            sender_type: SenderType::Bot,
            sender_name: "Chatbot",
            content: reply,
        })
        .await?;
    }

    Ok(Redirect::back())
}

fn bot_reply(content: &str) -> String {
    let text = content.to_lowercase();

    if text.contains("jam") {
        "Kami beroperasi 24 jam untuk chatbot; tim agen tersedia pada jam kerja yang tertera di halaman bantuan."
            .to_string()
    } else if text.contains("sandi") || text.contains("password") {
        "Untuk mengatur ulang kata sandi, gunakan tautan \u{201c}Lupa kata sandi\u{201d} pada halaman masuk, atau buat tiket bila Anda terkunci dari akun.".to_string()
    } else if text.contains("tiket") {
        "Anda bisa membuat tiket resmi dari menu Tiket agar masalah ditindaklanjuti dengan nomor tiket dan status terpantau.".to_string()
    } else {
        "Maaf, saya belum menemukan jawaban yang cocok. Anda bisa menanyakan dengan kata lain, membuat tiket agar tim kami menindaklanjuti, atau berbicara langsung dengan agen.".to_string()
    }
}
