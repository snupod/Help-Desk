use laravel::mail::{self, Mailable, Message};
use laravel::storage;
use laravel::testing::prelude::*;

const PROBE_PATH: &str = "pilot/probe.txt";
const PROBE_MAIL_SUBJECT: &str = "Probe pilot HelpDesk";

struct PilotMail;

impl Mailable for PilotMail {
    fn build(&self) -> laravel::Result<Message> {
        Ok(Message::new()
            .subject(PROBE_MAIL_SUBJECT)
            .text("Halo dari pilot Laravel for Rust melalui transport SMTP custom."))
    }
}

#[laravel::test]
#[ignore = "membutuhkan Mailpit nyata di SMTP_HOST:SMTP_PORT (default 127.0.0.1:1025)"]
async fn pilot_mail_reaches_mailpit(app: Application) -> laravel::Result<()> {
    let _ = app;

    mail::mailer("smtp").to("pilot@helpdesk.test").send(PilotMail).await?;

    Ok(())
}

#[laravel::test]
#[ignore = "membutuhkan RustFS (S3) nyata dengan bucket dari AWS_BUCKET"]
async fn pilot_storage_roundtrip_on_rustfs(app: Application) -> laravel::Result<()> {
    let _ = app;

    storage::put(PROBE_PATH, "halo dari pilot Laravel for Rust").await?;

    assert!(storage::exists(PROBE_PATH).await?);

    let contents = storage::get(PROBE_PATH).await?;
    assert_eq!(String::from_utf8_lossy(&contents), "halo dari pilot Laravel for Rust");

    storage::delete(PROBE_PATH).await?;
    assert!(storage::missing(PROBE_PATH).await?);

    Ok(())
}
