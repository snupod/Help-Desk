use laravel::config::mail::MailerConfig;
use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::mail::{SmtpConfig, SmtpTransport};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .routes(routes::webhooks::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            // nginx di server yang sama meneruskan permintaan; percaya header
            // X-Forwarded-* dari 127.0.0.1 agar skema https dan IP klien terbaca benar.
            middleware.trust_proxies(["127.0.0.1"]);

            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(crate::http::middleware::demo::setelah_keluar)
                    .append(example_middleware);
            });
        })
        .with_config(|config, env| {
            config.set(SmtpConfig {
                host: env.get("SMTP_HOST").unwrap_or_else(|| "127.0.0.1".into()),
                port: env.get("SMTP_PORT").unwrap_or(1025),
            });

            config.mail.add_mailer("smtp", MailerConfig::custom("smtp"));
        })
        .with_services(|app| {
            app.mail().extend("smtp", async |app, _mailer| {
                let config = app.config().section::<SmtpConfig>();

                Ok(SmtpTransport {
                    host: config.host.clone(),
                    port: config.port,
                })
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
