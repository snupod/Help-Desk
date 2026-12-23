use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct WhatsApp {
    /// Token yang kita tentukan sendiri untuk verifikasi webhook saat pendaftaran di Meta.
    #[env("WHATSAPP_VERIFY_TOKEN")]
    pub verify_token: Option<String>,
    /// App Secret dari aplikasi Meta, dipakai memverifikasi X-Hub-Signature-256.
    #[env("WHATSAPP_APP_SECRET")]
    pub app_secret: Option<String>,
    /// Access token sementara/permanen untuk Graph API.
    #[env("WHATSAPP_ACCESS_TOKEN")]
    pub access_token: Option<String>,
    /// ID nomor telepon bisnis di Meta.
    #[env("WHATSAPP_PHONE_NUMBER_ID")]
    pub phone_number_id: Option<String>,
    #[env("WHATSAPP_API_VERSION", default = "v23.0")]
    pub api_version: String,
}

impl WhatsApp {
    pub fn can_receive(&self) -> bool {
        self.verify_token.is_some() && self.app_secret.is_some()
    }

    pub fn can_send(&self) -> bool {
        self.access_token.is_some() && self.phone_number_id.is_some()
    }

    pub fn is_configured(&self) -> bool {
        self.can_receive() && self.can_send()
    }
}

#[derive(Debug, Clone, Section)]
pub struct Discord {
    #[env("DISCORD_APPLICATION_ID")]
    pub application_id: Option<String>,
    /// Public key aplikasi Discord, dipakai memverifikasi X-Signature-Ed25519.
    #[env("DISCORD_PUBLIC_KEY")]
    pub public_key: Option<String>,
    #[env("DISCORD_BOT_TOKEN")]
    pub bot_token: Option<String>,
    /// URL incoming webhook untuk notifikasi tiket ke channel.
    #[env("DISCORD_WEBHOOK_URL")]
    pub webhook_url: Option<String>,
}

impl Discord {
    pub fn can_respond(&self) -> bool {
        self.public_key.is_some()
    }

    pub fn can_send(&self) -> bool {
        self.bot_token.is_some()
    }

    pub fn can_notify(&self) -> bool {
        self.webhook_url.is_some()
    }
}
