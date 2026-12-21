use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Role, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let akun = [
        ("Pelanggan Uji", "customer@helpdesk.test", Role::Customer),
        ("Agen Uji", "support@helpdesk.test", Role::Agent),
        ("Admin Uji", "admin@helpdesk.test", Role::Admin),
    ];

    for (nama, email, role) in akun {
        User::first_or_create(
            User::email.eq(email),
            create!(User {
                name: nama,
                password: "password123",
                role,
                ..
            }),
        )
        .await?;
    }

    Ok(())
}
