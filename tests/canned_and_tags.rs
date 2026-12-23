use app::models::{CannedResponse, Role, Tag, Ticket, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn staff_manage_canned_responses(app: Application) -> laravel::Result<()> {
    let agent = create!(User::factory() { role: Role::Agent }).await?;
    let customer = User::factory().create().await?;

    app.get("/canned-responses")
        .acting_as(&customer)
        .await
        .assert_not_found();

    app.post("/canned-responses")
        .acting_as(&agent)
        .form([
            ("title", "Salam"),
            ("body", "Halo, terima kasih sudah menghubungi kami."),
        ])
        .await
        .assert_redirect();

    app.assert_database_has("canned_responses", json!({ "title": "Salam" }))
        .await;

    let canned = CannedResponse::query().first().await?.unwrap();

    app.delete(format!("/canned-responses/{}", canned.id))
        .acting_as(&agent)
        .await
        .assert_redirect();

    app.assert_database_count("canned_responses", 0).await;

    Ok(())
}

#[laravel::test]
async fn staff_can_tag_tickets_and_customers_cannot_see_tags(app: Application) -> laravel::Result<()> {
    let agent = create!(User::factory() { role: Role::Agent }).await?;
    let customer = User::factory().create().await?;
    let ticket = create!(Ticket {
        customer_id: customer.id,
        subject: "Masalah jaringan",
        description: "Koneksi putus.",
    })
    .await?;

    app.post(format!("/tickets/{}/tags", ticket.id))
        .acting_as(&agent)
        .form([("name", "vip")])
        .await
        .assert_redirect();

    app.assert_database_has("tags", json!({ "name": "vip" })).await;
    app.assert_database_count("tag_ticket", 1).await;

    app.post(format!("/tickets/{}/tags", ticket.id))
        .acting_as(&agent)
        .form([("name", "vip")])
        .await
        .assert_redirect();
    app.assert_database_count("tag_ticket", 1).await;

    app.get(format!("/tickets/{}", ticket.id))
        .acting_as(&customer)
        .await
        .assert_ok()
        .assert_dont_see("vip");

    app.get(format!("/tickets/{}", ticket.id))
        .acting_as(&agent)
        .await
        .assert_ok()
        .assert_see("vip");

    let tag = Tag::query().first().await?.unwrap();

    app.delete(format!("/tickets/{}/tags/{}", ticket.id, tag.id))
        .acting_as(&agent)
        .await
        .assert_redirect();

    app.assert_database_count("tag_ticket", 0).await;

    app.post(format!("/tickets/{}/tags", ticket.id))
        .acting_as(&customer)
        .form([("name", "rahasia")])
        .await
        .assert_not_found();

    Ok(())
}
