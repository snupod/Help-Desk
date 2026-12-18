use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Role, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!([
        User {
            name: "Pelanggan Uji",
            email: "customer@helpdesk.test",
            password: "password123",
            role: Role::Customer,
        },
        User {
            name: "Agen Uji",
            email: "support@helpdesk.test",
            password: "password123",
            role: Role::Agent,
        },
        User {
            name: "Admin Uji",
            email: "admin@helpdesk.test",
            password: "password123",
            role: Role::Admin,
        },
    ])
    .await?;

    Ok(())
}
