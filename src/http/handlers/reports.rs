use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Priority, Role, Ticket, TicketStatus, User};

#[derive(Serialize)]
pub struct CountRow {
    pub label: String,
    pub count: u64,
}

#[derive(Serialize)]
pub struct DailyCount {
    pub date: String,
    pub count: u64,
}

#[derive(Serialize)]
pub struct AgentLoad {
    pub name: String,
    pub open: u64,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    if !user.is_staff() {
        laravel::abort!(404);
    }

    let total = Ticket::query().count().await?;

    let by_status = vec![
        CountRow {
            label: "Terbuka".into(),
            count: Ticket::query()
                .filter(Ticket::status.eq(TicketStatus::Open))
                .count()
                .await?,
        },
        CountRow {
            label: "Diproses".into(),
            count: Ticket::query()
                .filter(Ticket::status.eq(TicketStatus::InProgress))
                .count()
                .await?,
        },
        CountRow {
            label: "Selesai".into(),
            count: Ticket::query()
                .filter(Ticket::status.eq(TicketStatus::Resolved))
                .count()
                .await?,
        },
        CountRow {
            label: "Ditutup".into(),
            count: Ticket::query()
                .filter(Ticket::status.eq(TicketStatus::Closed))
                .count()
                .await?,
        },
    ];

    let by_priority = vec![
        CountRow {
            label: "Tinggi".into(),
            count: Ticket::query()
                .filter(Ticket::priority.eq(Priority::High))
                .count()
                .await?,
        },
        CountRow {
            label: "Sedang".into(),
            count: Ticket::query()
                .filter(Ticket::priority.eq(Priority::Medium))
                .count()
                .await?,
        },
        CountRow {
            label: "Rendah".into(),
            count: Ticket::query()
                .filter(Ticket::priority.eq(Priority::Low))
                .count()
                .await?,
        },
    ];

    let average_rating: Option<f64> = Ticket::query()
        .filter(Ticket::rating.is_not_null())
        .avg(Ticket::rating)
        .await?;

    let breached = Ticket::query()
        .filter(Ticket::sla_breached_at.is_not_null())
        .count()
        .await?;

    let cutoff = laravel::now().timestamp().minus(13.days());
    let recent = Ticket::query().filter(Ticket::created_at.ge(cutoff)).get().await?;

    let mut per_day: HashMap<String, u64> = HashMap::new();
    for ticket in &recent {
        *per_day.entry(ticket.created_at.format("%Y-%m-%d")).or_default() += 1;
    }

    let daily: Vec<DailyCount> = (0..14)
        .rev()
        .map(|days_ago| {
            let date = laravel::now().timestamp().minus(days_ago.days()).format("%Y-%m-%d");

            DailyCount {
                count: per_day.get(&date).copied().unwrap_or(0),
                date,
            }
        })
        .collect();

    let agents = User::query()
        .filter(User::role.eq(Role::Agent) | User::role.eq(Role::Admin))
        .order_by(User::name)
        .get()
        .await?;

    let mut agent_load = Vec::with_capacity(agents.len());
    for agent in agents {
        let open = Ticket::query()
            .filter(
                Ticket::agent_id.eq(agent.id)
                    & (Ticket::status.eq(TicketStatus::Open) | Ticket::status.eq(TicketStatus::InProgress)),
            )
            .count()
            .await?;

        agent_load.push(AgentLoad { name: agent.name, open });
    }

    Ok(inertia::render(
        "Reports/Index",
        props! {
            total,
            by_status,
            by_priority,
            daily,
            average_rating,
            breached,
            agent_load,
        },
    ))
}
