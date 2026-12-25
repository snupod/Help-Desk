use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::jobs::NotifyDiscordTicket;
use crate::models::{
    CannedResponse, Priority, Role, Tag, Ticket, TicketEvent, TicketEventKind, TicketPolicy, TicketReply, TicketStatus,
    User,
};
use crate::services::tickets as ticket_service;

#[laravel::input(fills = Ticket)]
#[validate(authenticated)]
pub struct NewTicket {
    #[validate(required, max_length(255))]
    pub subject: String,
    #[validate(required)]
    pub description: String,
    #[validate(required, one_of(["Umum", "Teknis", "Penagihan", "Layanan"]))]
    pub category: String,
    #[validate(required)]
    pub priority: Priority,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateTicket {
    #[validate(required)]
    pub status: TicketStatus,
    #[validate(required)]
    pub priority: Priority,
    pub agent_id: Option<u64>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum InboxFilter {
    #[default]
    All,
    Mine,
    Unassigned,
    Closed,
}

#[derive(Serialize)]
#[laravel::query]
pub struct TicketFilters {
    status: Option<TicketStatus>,
    priority: Option<Priority>,
    inbox: Option<InboxFilter>,
    q: Option<String>,
}

#[derive(Serialize)]
pub struct TicketCounts {
    pub all: u64,
    pub open: u64,
    pub in_progress: u64,
    pub resolved: u64,
    pub closed: u64,
    pub mine: u64,
    pub unassigned: u64,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<TicketFilters>,
) -> laravel::Result<Page> {
    let mut query = Ticket::query().latest(Ticket::updated_at);

    if !user.is_staff() {
        query = query.filter(Ticket::customer_id.eq(user.id));
    }

    if let Some(status) = filters.status {
        query = query.filter(Ticket::status.eq(status));
    }

    if let Some(priority) = filters.priority {
        query = query.filter(Ticket::priority.eq(priority));
    }

    match filters.inbox {
        Some(InboxFilter::Mine) => query = query.filter(Ticket::agent_id.eq(user.id)),
        Some(InboxFilter::Unassigned) => query = query.filter(Ticket::agent_id.is_null()),
        Some(InboxFilter::Closed) => query = query.filter(Ticket::status.eq(TicketStatus::Closed)),
        _ => {}
    }

    if let Some(search) = filters.q.as_deref().map(str::trim).filter(|search| !search.is_empty()) {
        query = query.filter(Ticket::subject.contains(search) | Ticket::description.contains(search));
    }

    let tickets = query.get().await?;

    let counts = TicketCounts {
        all: count_tickets(&user, None, None).await?,
        open: count_tickets(&user, Some(TicketStatus::Open), None).await?,
        in_progress: count_tickets(&user, Some(TicketStatus::InProgress), None).await?,
        resolved: count_tickets(&user, Some(TicketStatus::Resolved), None).await?,
        closed: count_tickets(&user, None, Some(InboxFilter::Closed)).await?,
        mine: count_tickets(&user, None, Some(InboxFilter::Mine)).await?,
        unassigned: count_tickets(&user, None, Some(InboxFilter::Unassigned)).await?,
    };

    let agents = staff_members().await?;

    Ok(inertia::render(
        "Tickets/Index",
        props! { tickets, filters, counts, agents },
    ))
}

pub async fn create() -> Page {
    inertia::render("Tickets/Create", props! {})
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewTicket>,
) -> laravel::Result<Redirect> {
    let ticket = create!(Ticket {
        customer_id: user.id,
        ..input
    })
    .await?;

    ticket_service::record_event(
        ticket.id,
        Some(user.id),
        TicketEventKind::Created,
        None,
        Some(&ticket.subject),
    )
    .await?;

    NotifyDiscordTicket { ticket_id: ticket.id }.dispatch().await?;

    crate::events::announce_ticket(&ticket).await;

    Ok(redirect!(show, &ticket))
}

pub async fn show(Authenticated(user): Authenticated<User>, ticket: Ticket) -> laravel::Result<Page> {
    let user_ref: &User = &user;
    user_ref.authorize(TicketPolicy::view, &ticket).await?;

    let mut replies_query = TicketReply::query()
        .filter(TicketReply::ticket_id.eq(ticket.id))
        .order_by(TicketReply::created_at)
        .order_by(TicketReply::id);

    if !user.is_staff() {
        replies_query = replies_query.filter(TicketReply::is_internal.eq(false));
    }

    let replies = replies_query.get().await?;

    let events = TicketEvent::query()
        .filter(TicketEvent::ticket_id.eq(ticket.id))
        .order_by(TicketEvent::created_at)
        .order_by(TicketEvent::id)
        .get()
        .await?;

    let agents = staff_members().await?;

    let tags = if user.is_staff() {
        ticket.tags().query().order_by(Tag::name).get().await?
    } else {
        Vec::new()
    };

    let canned_responses = if user.is_staff() {
        CannedResponse::query().order_by(CannedResponse::title).get().await?
    } else {
        Vec::new()
    };

    Ok(inertia::render(
        "Tickets/Show",
        props! { ticket, replies, events, agents, tags, canned_responses },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut ticket: Ticket,
    Valid(input): Valid<UpdateTicket>,
) -> laravel::Result<Redirect> {
    let user_ref: &User = &user;
    user_ref.authorize(TicketPolicy::update, &ticket).await?;

    if let Some(agent_id) = input.agent_id {
        let Some(agent) = User::find(agent_id).await? else {
            laravel::abort!(422, "Agen tidak ditemukan.");
        };

        if !agent.is_staff() || !agent.is_active {
            laravel::abort!(422, "Pengguna yang dipilih bukan agen aktif.");
        }
    }

    let old_status = ticket.status;
    let old_priority = ticket.priority;
    let old_agent = ticket.agent_id;

    let resolved_at = if matches!(input.status, TicketStatus::Resolved | TicketStatus::Closed) {
        ticket.resolved_at.or(Some(laravel::now().timestamp()))
    } else {
        None
    };

    update!(ticket {
        status: input.status,
        priority: input.priority,
        agent_id: input.agent_id,
        resolved_at,
    })
    .await?;

    if old_status != ticket.status {
        ticket_service::record_event(
            ticket.id,
            Some(user.id),
            TicketEventKind::StatusChanged,
            Some(old_status.label()),
            Some(ticket.status.label()),
        )
        .await?;
    }

    if old_priority != ticket.priority {
        ticket_service::record_event(
            ticket.id,
            Some(user.id),
            TicketEventKind::PriorityChanged,
            Some(old_priority.label()),
            Some(ticket.priority.label()),
        )
        .await?;
    }

    if old_agent != ticket.agent_id {
        let old = old_agent.map(|id| id.to_string());
        let new = ticket.agent_id.map(|id| id.to_string());

        ticket_service::record_event(
            ticket.id,
            Some(user.id),
            TicketEventKind::Assigned,
            old.as_deref(),
            new.as_deref(),
        )
        .await?;
    }

    crate::events::announce_ticket(&ticket).await;

    Ok(redirect!(show, &ticket))
}

#[derive(serde::Serialize)]
struct StaffMember {
    id: u64,
    name: String,
}

async fn staff_members() -> laravel::Result<Vec<StaffMember>> {
    let users = User::query()
        .filter(User::role.eq(Role::Agent) | User::role.eq(Role::Admin))
        .order_by(User::name)
        .get()
        .await?;

    Ok(users
        .into_iter()
        .map(|member| StaffMember {
            id: member.id,
            name: member.name,
        })
        .collect())
}

async fn count_tickets(user: &User, status: Option<TicketStatus>, inbox: Option<InboxFilter>) -> laravel::Result<u64> {
    let mut query = Ticket::query();

    if !user.is_staff() {
        query = query.filter(Ticket::customer_id.eq(user.id));
    }

    if let Some(status) = status {
        query = query.filter(Ticket::status.eq(status));
    }

    match inbox {
        Some(InboxFilter::Mine) => query = query.filter(Ticket::agent_id.eq(user.id)),
        Some(InboxFilter::Unassigned) => query = query.filter(Ticket::agent_id.is_null()),
        Some(InboxFilter::Closed) => query = query.filter(Ticket::status.eq(TicketStatus::Closed)),
        _ => {}
    }

    query.count().await
}
