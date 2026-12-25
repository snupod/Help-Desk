use laravel::db;
use laravel::hash::Password;
use laravel::model::create;
use laravel::str;
use sha2::{Digest, Sha256};

use crate::models::{
    Conversation, ConversationStatus, IntegrationChannel, IntegrationIdentity, IntegrationProvider, Message,
    SenderType, Ticket, TicketEventKind, User,
};

/// Temukan pengguna dari identitas kanal, atau buat akun baru untuk pelanggan tersebut.
pub async fn user_for_identity(
    provider: IntegrationProvider,
    external_id: &str,
    display_name: &str,
) -> laravel::Result<User> {
    if let Some(identity) = IntegrationIdentity::query()
        .filter(IntegrationIdentity::provider.eq(provider) & IntegrationIdentity::external_id.eq(external_id))
        .first()
        .await?
    {
        return User::find_or_fail(identity.user_id).await;
    }

    let password = Password::from(str::random(48));
    let name = if display_name.trim().is_empty() {
        format!("Pengguna {}", provider.label())
    } else {
        display_name.trim().to_string()
    };
    let email = format!("{}@{}.local", email_local_part(external_id), provider_slug(provider));

    let created = db::transaction(async |_tx| {
        let user = create!(User {
            name: &name,
            email: &email,
            password: &password,
        })
        .await?;

        create!(IntegrationIdentity {
            provider,
            external_id,
            user_id: user.id,
        })
        .await?;

        Ok(user)
    })
    .await;

    match created {
        Ok(user) => Ok(user),
        Err(err) if db::is_unique_violation(&err) => {
            if let Some(identity) = IntegrationIdentity::query()
                .filter(IntegrationIdentity::provider.eq(provider) & IntegrationIdentity::external_id.eq(external_id))
                .first()
                .await?
            {
                return User::find_or_fail(identity.user_id).await;
            }

            Err(err)
        }
        Err(err) => Err(err),
    }
}

/// Percakapan terbuka terakhir untuk kanal yang sama, atau percakapan baru.
pub async fn conversation_for(
    customer: &User,
    channel: IntegrationChannel,
    external_id: &str,
) -> laravel::Result<Conversation> {
    if let Some(conversation) = Conversation::query()
        .filter(
            Conversation::customer_id.eq(customer.id)
                & Conversation::channel.eq(channel)
                & Conversation::external_id.eq(external_id)
                & Conversation::status.ne(ConversationStatus::Closed),
        )
        .latest(Conversation::id)
        .first()
        .await?
    {
        return Ok(conversation);
    }

    create!(Conversation {
        customer_id: customer.id,
        channel,
        external_id,
    })
    .await
}

/// Simpan pesan pelanggan; `None` bila pesan dengan ID eksternal yang sama sudah pernah masuk.
pub async fn record_customer_message(
    conversation: &Conversation,
    customer_name: &str,
    content: &str,
    external_id: Option<&str>,
) -> laravel::Result<Option<Message>> {
    if let Some(external_id) = external_id
        && Message::query()
            .filter(Message::external_id.eq(external_id))
            .first()
            .await?
            .is_some()
    {
        return Ok(None);
    }

    let message = match create!(Message {
        conversation_id: conversation.id,
        sender_type: SenderType::Customer,
        sender_name: customer_name,
        content,
        external_id,
    })
    .await
    {
        Ok(message) => message,
        Err(err) if external_id.is_some() && db::is_unique_violation(&err) => return Ok(None),
        Err(err) => return Err(err),
    };

    crate::events::announce_message(&message, conversation).await;

    Ok(Some(message))
}

pub async fn create_ticket(
    customer: &User,
    channel: IntegrationChannel,
    subject: &str,
    description: &str,
) -> laravel::Result<Ticket> {
    let ticket = create!(Ticket {
        customer_id: customer.id,
        channel,
        subject: truncate_chars(subject, 255),
        description,
    })
    .await?;

    crate::services::tickets::record_event(
        ticket.id,
        Some(customer.id),
        TicketEventKind::Created,
        None,
        Some(&ticket.subject),
    )
    .await?;

    crate::events::announce_ticket(&ticket).await;

    Ok(ticket)
}

/// Buat tiket dari pesan chat bila pelanggan meminta lewat perintah sederhana.
pub fn is_ticket_request(content: &str) -> bool {
    let text = content.trim().to_lowercase();

    text.starts_with("/tiket") || text.starts_with("buat tiket") || text.starts_with("buka tiket")
}

pub fn ticket_subject(content: &str) -> String {
    let first_line = content.lines().next().unwrap_or(content).trim();
    let stripped = first_line
        .trim_start_matches("/tiket")
        .trim_start_matches("buat tiket")
        .trim_start_matches("buka tiket")
        .trim();

    truncate_chars(if stripped.is_empty() { first_line } else { stripped }, 80)
}

pub fn truncate_chars(value: &str, max: usize) -> String {
    if value.chars().count() <= max {
        return value.to_string();
    }

    let mut truncated: String = value.chars().take(max.saturating_sub(1)).collect();
    truncated.push('…');
    truncated
}

fn provider_slug(provider: IntegrationProvider) -> &'static str {
    match provider {
        IntegrationProvider::Whatsapp => "whatsapp",
        IntegrationProvider::Discord => "discord",
    }
}

fn email_local_part(external_id: &str) -> String {
    let cleaned: String = external_id
        .chars()
        .filter(|character| character.is_ascii_alphanumeric())
        .take(32)
        .collect();

    let mut hasher = Sha256::new();
    hasher.update(external_id.as_bytes());
    let hash_prefix = &hex::encode(hasher.finalize())[..12];

    if cleaned.is_empty() {
        format!("pelanggan-{hash_prefix}")
    } else {
        format!("{cleaned}-{hash_prefix}")
    }
}
