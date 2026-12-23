use app::jobs::SendDiscordNotification;
use app::models::{Priority, Role, Ticket, TicketStatus, User};
use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

#[laravel::test]
async fn sla_check_warns_once_then_breaches_once(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let customer = User::factory().create().await?;

    let warning = create!(Ticket {
        customer_id: customer.id,
        subject: "Hampir lewat SLA",
        description: "Prioritas sedang, dibuat 21 jam lalu.",
        priority: Priority::Medium,
        created_at: laravel::now().timestamp().minus(21.hours()),
    })
    .await?;

    app.command("tickets:sla-check").await.assert_successful();

    let reloaded = Ticket::find(warning.id).await?.unwrap();
    assert!(reloaded.sla_warned_at.is_some());
    assert!(reloaded.sla_breached_at.is_none());
    app.assert_database_has(
        "ticket_events",
        json!({ "ticket_id": warning.id, "kind": "sla_warning" }),
    )
    .await;
    queue.assert_pushed_times::<SendDiscordNotification>(1);

    let breach = create!(Ticket {
        customer_id: customer.id,
        subject: "Sudah lewat SLA",
        description: "Prioritas tinggi, dibuat 5 jam lalu.",
        priority: Priority::High,
        created_at: laravel::now().timestamp().minus(5.hours()),
    })
    .await?;

    app.command("tickets:sla-check").await.assert_successful();

    let reloaded = Ticket::find(breach.id).await?.unwrap();
    assert!(reloaded.sla_breached_at.is_some());
    app.assert_database_has(
        "ticket_events",
        json!({ "ticket_id": breach.id, "kind": "sla_breached" }),
    )
    .await;

    app.command("tickets:sla-check").await.assert_successful();
    queue.assert_pushed_times::<SendDiscordNotification>(2);

    Ok(())
}

#[laravel::test]
async fn staff_can_assign_an_agent_and_resolve_a_ticket(app: Application) -> laravel::Result<()> {
    let customer = User::factory().create().await?;
    let agent = create!(User::factory() { role: Role::Agent }).await?;
    let ticket = create!(Ticket {
        customer_id: customer.id,
        subject: "Perlu agen",
        description: "Mohon ditangani.",
    })
    .await?;
    let agent_id = agent.id.to_string();

    app.post(format!("/tickets/{}", ticket.id))
        .acting_as(&agent)
        .form([
            ("status", "in_progress"),
            ("priority", "medium"),
            ("agent_id", agent_id.as_str()),
        ])
        .await
        .assert_redirect_to(format!("/tickets/{}", ticket.id));

    app.assert_database_has(
        "ticket_events",
        json!({ "ticket_id": ticket.id, "kind": "assigned", "new_value": agent_id }),
    )
    .await;
    app.assert_database_has(
        "tickets",
        json!({ "id": ticket.id, "agent_id": agent.id, "status": "in_progress" }),
    )
    .await;

    app.post(format!("/tickets/{}", ticket.id))
        .acting_as(&agent)
        .form([("status", "resolved"), ("priority", "medium")])
        .await
        .assert_redirect_to(format!("/tickets/{}", ticket.id));

    let resolved = Ticket::find(ticket.id).await?.unwrap();
    assert!(resolved.resolved_at.is_some(), "resolved_at harus terisi");
    app.assert_database_has(
        "ticket_events",
        json!({ "ticket_id": ticket.id, "kind": "status_changed" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn replies_move_the_ticket_to_in_progress_and_internal_notes_stay_hidden(
    app: Application,
) -> laravel::Result<()> {
    let customer = User::factory().create().await?;
    let agent = create!(User::factory() { role: Role::Agent }).await?;
    let ticket = create!(Ticket {
        customer_id: customer.id,
        subject: "Perlu balasan",
        description: "Tolong dibantu.",
    })
    .await?;

    app.post(format!("/tickets/{}/replies", ticket.id))
        .acting_as(&agent)
        .form([("content", "Kami sedang memeriksa.")])
        .await
        .assert_redirect();

    app.assert_database_has(
        "ticket_replies",
        json!({ "ticket_id": ticket.id, "is_internal": false }),
    )
    .await;
    app.assert_database_has("tickets", json!({ "id": ticket.id, "status": "in_progress" }))
        .await;

    app.post(format!("/tickets/{}/replies", ticket.id))
        .acting_as(&agent)
        .form([("content", "catatan rahasia"), ("is_internal", "on")])
        .await
        .assert_redirect();

    app.get(format!("/tickets/{}", ticket.id))
        .acting_as(&customer)
        .await
        .assert_ok()
        .assert_dont_see("catatan rahasia");

    app.get(format!("/tickets/{}", ticket.id))
        .acting_as(&agent)
        .await
        .assert_ok()
        .assert_see("catatan rahasia");

    Ok(())
}

#[laravel::test]
async fn ticket_inbox_filters_by_search_and_status(app: Application) -> laravel::Result<()> {
    let agent = create!(User::factory() { role: Role::Agent }).await?;

    create!(Ticket {
        customer_id: agent.id,
        subject: "Printer macet total",
        description: "Perangkat kantor.",
    })
    .await?;
    create!(Ticket {
        customer_id: agent.id,
        subject: "Email tidak terkirim",
        description: "SMTP menolak.",
        status: TicketStatus::Resolved,
    })
    .await?;

    app.get("/tickets?q=printer")
        .acting_as(&agent)
        .await
        .assert_ok()
        .assert_see("Printer macet total")
        .assert_dont_see("Email tidak terkirim");

    app.get("/tickets?status=resolved")
        .acting_as(&agent)
        .await
        .assert_ok()
        .assert_see("Email tidak terkirim")
        .assert_dont_see("Printer macet total");

    Ok(())
}

#[laravel::test]
async fn reports_page_is_only_visible_to_staff(app: Application) -> laravel::Result<()> {
    let customer = User::factory().create().await?;
    let agent = create!(User::factory() { role: Role::Agent }).await?;

    app.get("/reports").acting_as(&customer).await.assert_not_found();

    app.get("/reports")
        .acting_as(&agent)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Reports/Index");

    Ok(())
}

#[laravel::test]
async fn customers_can_rate_only_their_own_resolved_ticket(app: Application) -> laravel::Result<()> {
    let customer = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    let ticket = create!(Ticket {
        customer_id: customer.id,
        subject: "Sudah selesai",
        description: "Mohon dinilai.",
        status: TicketStatus::Resolved,
    })
    .await?;

    app.post(format!("/tickets/{}/rating", ticket.id))
        .acting_as(&stranger)
        .form([("rating", "5")])
        .await
        .assert_not_found();

    app.post(format!("/tickets/{}/rating", ticket.id))
        .acting_as(&customer)
        .form([("rating", "5")])
        .await
        .assert_redirect();

    app.assert_database_has("tickets", json!({ "id": ticket.id, "rating": 5 }))
        .await;
    app.assert_database_has("ticket_events", json!({ "ticket_id": ticket.id, "kind": "rated" }))
        .await;

    Ok(())
}
