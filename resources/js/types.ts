export interface PilotUser {
    id: number;
    name: string;
    email: string;
    role: 'customer' | 'agent' | 'admin';
    is_active: boolean;
}

export type IntegrationChannel = 'web' | 'whatsapp' | 'discord';

export interface Ticket {
    id: number;
    customer_id: number;
    agent_id: number | null;
    subject: string;
    description: string;
    category: string;
    priority: 'low' | 'medium' | 'high';
    status: 'open' | 'in_progress' | 'resolved' | 'closed';
    channel: IntegrationChannel;
    rating: number | null;
    sla_warned_at: string | null;
    sla_breached_at: string | null;
    resolved_at: string | null;
    created_at: string;
    updated_at: string;
}

export type TicketEventKind =
    | 'created'
    | 'status_changed'
    | 'priority_changed'
    | 'assigned'
    | 'sla_warning'
    | 'sla_breached'
    | 'rated'
    | 'replied';

export interface TicketEvent {
    id: number;
    ticket_id: number;
    actor_id: number | null;
    kind: TicketEventKind;
    old_value: string | null;
    new_value: string | null;
    created_at: string;
    updated_at: string;
}

export interface TicketReply {
    id: number;
    ticket_id: number;
    author_id: number | null;
    is_internal: boolean;
    content: string;
    created_at: string;
    updated_at: string;
}

export interface TicketFilters {
    status: Ticket['status'] | null;
    priority: Ticket['priority'] | null;
    inbox: 'all' | 'mine' | 'unassigned' | 'closed' | null;
    q: string | null;
}

export interface TicketCounts {
    all: number;
    open: number;
    in_progress: number;
    resolved: number;
    closed: number;
    mine: number;
    unassigned: number;
}

export interface Tag {
    id: number;
    name: string;
    created_at: string;
    updated_at: string;
}

export interface CannedResponse {
    id: number;
    title: string;
    body: string;
    created_by: number | null;
    created_at: string;
    updated_at: string;
}

export interface CountRow {
    label: string;
    count: number;
}

export interface DailyCount {
    date: string;
    count: number;
}

export interface AgentLoad {
    name: string;
    open: number;
}

export interface Conversation {
    id: number;
    customer_id: number;
    agent_id: number | null;
    status: 'bot' | 'waiting' | 'active' | 'closed';
    channel: IntegrationChannel;
    external_id: string | null;
    rating: number | null;
    created_at: string;
    updated_at: string;
}

export interface Message {
    id: number;
    conversation_id: number;
    sender_type: 'customer' | 'agent' | 'bot' | 'system';
    sender_id: number | null;
    sender_name: string | null;
    content: string;
    external_id: string | null;
    created_at: string;
    updated_at: string;
}

export interface IntegrationLog {
    id: number;
    provider: 'whatsapp' | 'discord';
    direction: 'inbound' | 'outbound';
    event: string;
    status: 'received' | 'processed' | 'ignored' | 'sent' | 'failed';
    external_id: string | null;
    conversation_id: number | null;
    ticket_id: number | null;
    payload: string | null;
    error: string | null;
    created_at: string;
    updated_at: string;
}

export const ticketStatusLabel: Record<Ticket['status'], string> = {
    open: 'Terbuka',
    in_progress: 'Diproses',
    resolved: 'Selesai',
    closed: 'Ditutup',
};

export const priorityLabel: Record<Ticket['priority'], string> = {
    low: 'Rendah',
    medium: 'Sedang',
    high: 'Tinggi',
};

export const conversationStatusLabel: Record<Conversation['status'], string> = {
    bot: 'Chatbot',
    waiting: 'Menunggu agen',
    active: 'Aktif',
    closed: 'Ditutup',
};
