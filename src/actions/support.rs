use laravel::model::create;

use crate::models::{Conversation, Message, SenderType};

/// Jawaban bot berbasis aturan untuk pertanyaan umum pelanggan.
pub fn bot_reply(content: &str) -> String {
    let text = content.to_lowercase();

    if text.contains("jam") {
        "Kami beroperasi 24 jam untuk chatbot; tim agen tersedia pada jam kerja yang tertera di halaman bantuan."
            .to_string()
    } else if text.contains("sandi") || text.contains("password") {
        "Untuk mengatur ulang kata sandi, gunakan tautan “Lupa kata sandi” pada halaman masuk, atau buat tiket bila Anda terkunci dari akun.".to_string()
    } else if text.contains("tiket") {
        "Anda bisa membuat tiket resmi dari menu Tiket agar masalah ditindaklanjuti dengan nomor tiket dan status terpantau.".to_string()
    } else {
        "Maaf, saya belum menemukan jawaban yang cocok. Anda bisa menanyakan dengan kata lain, membuat tiket agar tim kami menindaklanjuti, atau berbicara langsung dengan agen.".to_string()
    }
}

pub async fn reply_as_bot(conversation: &Conversation, content: &str) -> laravel::Result<Message> {
    let message = create!(Message {
        conversation_id: conversation.id,
        sender_type: SenderType::Bot,
        sender_name: "Chatbot",
        content,
    })
    .await?;

    crate::events::announce_message(&message, conversation).await;

    Ok(message)
}
