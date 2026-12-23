use laravel::model::{create, update};

use crate::jobs::SendDiscordNotification;
use crate::models::{Ticket, TicketEvent, TicketEventKind, TicketStatus};

pub async fn record_event(
    ticket_id: u64,
    actor_id: Option<u64>,
    kind: TicketEventKind,
    old_value: Option<&str>,
    new_value: Option<&str>,
) -> laravel::Result<()> {
    create!(TicketEvent {
        ticket_id,
        actor_id,
        kind,
        old_value,
        new_value,
    })
    .await?;

    Ok(())
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct SlaCheck {
    pub warned: usize,
    pub breached: usize,
}

/// Beri peringatan pada 75% tenggat dan eskalasi saat tenggat terlewati, sekali per tiket.
pub async fn check_sla() -> laravel::Result<SlaCheck> {
    let tickets = Ticket::query()
        .filter(Ticket::status.eq(TicketStatus::Open) | Ticket::status.eq(TicketStatus::InProgress))
        .get()
        .await?;

    let now = laravel::now().timestamp();
    let mut result = SlaCheck::default();

    for mut ticket in tickets {
        if ticket.sla_breached_at.is_none() && now > ticket.sla_due_at() {
            let due = ticket.sla_due_at().to_string();

            update!(ticket {
                sla_breached_at: Some(now)
            })
            .await?;
            record_event(ticket.id, None, TicketEventKind::SlaBreached, None, Some(&due)).await?;
            crate::events::announce_ticket(&ticket).await;
            notify(format!(
                "🚨 **SLA terlampaui** · Tiket #{} · {}\nPrioritas {} · tenggat {}",
                ticket.id,
                ticket.subject,
                ticket.priority.label(),
                due,
            ))
            .await?;

            result.breached += 1;
        } else if ticket.sla_breached_at.is_none() && ticket.sla_warned_at.is_none() && now > ticket.sla_warn_at() {
            let due = ticket.sla_due_at().to_string();

            update!(ticket {
                sla_warned_at: Some(now)
            })
            .await?;
            record_event(ticket.id, None, TicketEventKind::SlaWarning, None, Some(&due)).await?;
            crate::events::announce_ticket(&ticket).await;
            notify(format!(
                "⚠️ **Peringatan SLA** · Tiket #{} · {}\nPrioritas {} · tenggat {}",
                ticket.id,
                ticket.subject,
                ticket.priority.label(),
                due,
            ))
            .await?;

            result.warned += 1;
        }
    }

    Ok(result)
}

async fn notify(content: String) -> laravel::Result<()> {
    SendDiscordNotification { content }.dispatch().await?;

    Ok(())
}
