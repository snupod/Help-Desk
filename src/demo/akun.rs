//! Akun demo: satu pengguna admin supaya demo yang baru dipulihkan langsung bisa dipakai masuk.

use laravel::model::create;

use crate::models::{Role, User};

/// Email akun demo.
pub const EMAIL: &str = "demo@helpdesk.test";

/// Sandi akun demo.
pub const SANDI: &str = "demo-helpdesk";

/// Pastikan akun admin demo ada. Aman dijalankan berulang.
pub async fn siapkan() -> laravel::Result<()> {
    if User::query().filter(User::email.eq(EMAIL)).first().await?.is_some() {
        return Ok(());
    }

    create!(User {
        name: "Admin Demo",
        email: EMAIL,
        password: SANDI,
        role: Role::Admin,
        is_active: true,
    })
    .await?;

    Ok(())
}
