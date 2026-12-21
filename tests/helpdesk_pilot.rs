use app::models::{Conversation, Role, Ticket, User};
use laravel::hash::PasswordHash;
use laravel::model::create;
use laravel::testing::prelude::*;

// Hash bcryptjs ($2b$10$) untuk kata sandi "password123", seperti yang tersimpan di aplikasi lama.
const LEGACY_BCRYPTJS_HASH: &str = "$2b$10$AGWdmdCX0LHLJIt3kCKkEunpQ9kJAOhfksJMlkEwO/3Bpv6XbmhY6";

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) {
    app.get("/tickets").await.assert_redirect_to("/login");
    app.get("/chat").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_can_log_in_and_reach_the_dashboard(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    response.assert_redirect_to("/dashboard").assert_authenticated_as(&user);

    app.get("/dashboard")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard");

    Ok(())
}

#[laravel::test]
async fn legacy_bcryptjs_hashes_verify_and_upgrade_on_login(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Pengguna Lama",
        email: "lama@helpdesk.test",
        password: PasswordHash::from(LEGACY_BCRYPTJS_HASH),
    })
    .await?;

    app.post("/login")
        .form([("email", "lama@helpdesk.test"), ("password", "password123")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    let reloaded = User::find(user.id).await?.unwrap();
    assert!(
        reloaded.password.as_str().starts_with("$2y$"),
        "hash lama harus naik kelas ke format $2y$ Laravel, dapat: {}",
        &reloaded.password.as_str()[..7.min(reloaded.password.as_str().len())]
    );

    Ok(())
}

#[laravel::test]
async fn inactive_users_cannot_log_in(app: Application) -> laravel::Result<()> {
    create!(User {
        name: "Nonaktif",
        email: "nonaktif@helpdesk.test",
        password: "password123",
        is_active: false,
    })
    .await?;

    app.post("/login")
        .from("/login")
        .form([("email", "nonaktif@helpdesk.test"), ("password", "password123")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn registration_creates_a_customer_and_logs_them_in(app: Application) -> laravel::Result<()> {
    let response = app
        .post("/register")
        .form([
            ("name", "Baru"),
            ("email", "baru@helpdesk.test"),
            ("password", "password123"),
            ("password_confirmation", "password123"),
        ])
        .await;

    response.assert_redirect_to("/dashboard").assert_authenticated();

    app.assert_database_has("users", json!({ "email": "baru@helpdesk.test", "role": "customer" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn customers_can_create_and_view_their_own_tickets(app: Application) -> laravel::Result<()> {
    let customer = User::factory().create().await?;

    app.post("/tickets")
        .acting_as(&customer)
        .form([
            ("subject", "Tidak bisa masuk"),
            ("description", "Kata sandi ditolak terus."),
            ("category", "Teknis"),
            ("priority", "high"),
        ])
        .await
        .assert_redirect();

    app.assert_database_has(
        "tickets",
        json!({ "subject": "Tidak bisa masuk", "priority": "high", "status": "open" }),
    )
    .await;

    let ticket = Ticket::first_where(Ticket::subject.eq("Tidak bisa masuk"))
        .await?
        .unwrap();

    app.get(format!("/tickets/{}", ticket.id))
        .acting_as(&customer)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Tickets/Show")
        .equals("ticket.subject", "Tidak bisa masuk");

    Ok(())
}

#[laravel::test]
async fn other_customers_cannot_view_someone_elses_ticket(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let stranger = User::factory().create().await?;

    let ticket = create!(Ticket {
        customer_id: owner.id,
        subject: "Rahasia",
        description: "Tidak untuk orang lain.",
    })
    .await?;

    app.get(format!("/tickets/{}", ticket.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn staff_can_update_ticket_status_and_priority(app: Application) -> laravel::Result<()> {
    let customer = User::factory().create().await?;
    let agent = create!(User::factory() { role: Role::Agent }).await?;

    let ticket = create!(Ticket {
        customer_id: customer.id,
        subject: "Perlu ditangani",
        description: "Mohon dibantu.",
    })
    .await?;

    app.post(format!("/tickets/{}", ticket.id))
        .acting_as(&agent)
        .form([("status", "resolved"), ("priority", "high")])
        .await
        .assert_redirect_to(format!("/tickets/{}", ticket.id));

    app.assert_database_has(
        "tickets",
        json!({ "id": ticket.id, "status": "resolved", "priority": "high" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn chat_flow_bot_reply_escalate_and_claim(app: Application) -> laravel::Result<()> {
    let customer = User::factory().create().await?;
    let agent = create!(User::factory() { role: Role::Agent }).await?;

    app.post("/chat").acting_as(&customer).await.assert_redirect();

    let conversation = Conversation::first_where(Conversation::customer_id.eq(customer.id))
        .await?
        .unwrap();

    app.post(format!("/chat/{}/messages", conversation.id))
        .acting_as(&customer)
        .form([("content", "Jam operasionalnya apa?")])
        .await
        .assert_redirect();

    app.assert_database_has(
        "messages",
        json!({ "conversation_id": conversation.id, "sender_type": "customer" }),
    )
    .await;
    app.assert_database_has(
        "messages",
        json!({ "conversation_id": conversation.id, "sender_type": "bot" }),
    )
    .await;

    app.post(format!("/chat/{}/escalate", conversation.id))
        .acting_as(&customer)
        .await
        .assert_redirect();

    app.assert_database_has("conversations", json!({ "id": conversation.id, "status": "waiting" }))
        .await;

    app.post(format!("/chat/{}/claim", conversation.id))
        .acting_as(&agent)
        .await
        .assert_redirect();

    app.assert_database_has(
        "conversations",
        json!({ "id": conversation.id, "status": "active", "agent_id": agent.id }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn strangers_cannot_post_to_someone_elses_conversation(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let stranger = User::factory().create().await?;

    let conversation = create!(Conversation { customer_id: owner.id }).await?;

    app.post(format!("/chat/{}/messages", conversation.id))
        .acting_as(&stranger)
        .form([("content", "Halo?")])
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_default_seeder_is_idempotent(app: Application) -> laravel::Result<()> {
    app.command("db:seed").await.assert_successful();
    app.command("db:seed").await.assert_successful();

    app.assert_database_count("users", 3).await;

    Ok(())
}

#[laravel::test]
async fn guests_cannot_open_the_chat_stream(app: Application) -> laravel::Result<()> {
    let customer = User::factory().create().await?;

    let conversation = create!(Conversation {
        customer_id: customer.id,
    })
    .await?;

    app.get(format!("/chat/{}/stream", conversation.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}
