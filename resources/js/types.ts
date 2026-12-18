export interface PilotUser {
    id: number;
    name: string;
    email: string;
    role: 'customer' | 'agent' | 'admin';
    is_active: boolean;
}

export interface Ticket {
    id: number;
    customer_id: number;
    agent_id: number | null;
    subject: string;
    description: string;
    category: string;
    priority: 'low' | 'medium' | 'high';
    status: 'open' | 'in_progress' | 'resolved' | 'closed';
    rating: number | null;
    created_at: string;
    updated_at: string;
}

export interface Conversation {
    id: number;
    customer_id: number;
    agent_id: number | null;
    status: 'bot' | 'waiting' | 'active' | 'closed';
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
