use laravel::mail::{Address, Email, SentMessage, Transport};
use lettre::message::header::{ContentDisposition, ContentType};
use lettre::message::{Mailbox, MultiPart, SinglePart};
use lettre::{AsyncSmtpTransport, AsyncTransport, Tokio1Executor};

pub struct SmtpConfig {
    pub host: String,
    pub port: u16,
}

pub struct SmtpTransport {
    pub host: String,
    pub port: u16,
}

impl Transport for SmtpTransport {
    async fn send(&self, email: &Email) -> laravel::Result<SentMessage> {
        let message = build_message(email).await?;

        let mailer = AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&self.host)
            .port(self.port)
            .build();

        match mailer.send(message).await {
            Ok(_) => Ok(SentMessage::new(email.id().to_string())),
            Err(error) => Err(laravel::Error::new(502, error)),
        }
    }
}

async fn build_message(email: &Email) -> laravel::Result<lettre::Message> {
    let mut builder = lettre::Message::builder()
        .from(mailbox(email.from()))
        .subject(email.subject().to_string());

    for to in email.to() {
        builder = builder.to(mailbox(to));
    }
    for cc in email.cc() {
        builder = builder.cc(mailbox(cc));
    }
    for bcc in email.bcc() {
        builder = builder.bcc(mailbox(bcc));
    }
    for reply_to in email.reply_to() {
        builder = builder.reply_to(mailbox(reply_to));
    }

    let body = match (email.text(), email.html()) {
        (Some(text), Some(html)) => MultiPart::alternative()
            .singlepart(SinglePart::plain(text.to_string()))
            .singlepart(SinglePart::html(html.to_string())),
        (Some(text), None) => MultiPart::alternative().singlepart(SinglePart::plain(text.to_string())),
        (None, Some(html)) => MultiPart::alternative().singlepart(SinglePart::html(html.to_string())),
        (None, None) => MultiPart::alternative().singlepart(SinglePart::plain(String::new())),
    };

    let message = if email.attachments().is_empty() {
        builder.multipart(body)
    } else {
        let mut mixed = MultiPart::mixed().multipart(body);

        for attachment in email.attachments() {
            let bytes = attachment.bytes().await?;
            let content_type: ContentType = attachment.mime_type().parse().unwrap_or(ContentType::TEXT_PLAIN);

            mixed = mixed.singlepart(
                SinglePart::builder()
                    .header(ContentDisposition::attachment(attachment.file_name()))
                    .header(content_type)
                    .body(bytes.to_vec()),
            );
        }

        builder.multipart(mixed)
    };

    message.map_err(|error| laravel::Error::new(500, error))
}

fn mailbox(address: &Address) -> Mailbox {
    let value = match address.name() {
        Some(name) => format!("{name} <{}>", address.email()),
        None => address.email().to_string(),
    };

    value.parse().expect("laravel mail address")
}
