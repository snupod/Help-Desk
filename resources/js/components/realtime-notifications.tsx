import { useEcho } from '@laravel/echo-react';

import { showNotification } from '../realtime';
import type { Message, PilotUser, Ticket } from '../types';

interface MessageCreatedPayload {
    message: Message;
    conversation_id: number;
    customer_id: number;
}

interface TicketChangedPayload {
    ticket_id: number;
    customer_id: number;
    subject: string;
    status: Ticket['status'];
    priority: Ticket['priority'];
}

/**
 * Berlangganan kanal pengguna/staf lewat Reverb dan tampilkan notifikasi browser.
 * Hanya dirender saat Realtime dikonfigurasi.
 */
export default function RealtimeNotifications({ user }: { user: PilotUser }) {
    const channel = user.role === 'customer' ? `users.${user.id}` : 'staff';

    useEcho<MessageCreatedPayload>(channel, 'MessageCreated', (payload) => {
        if (payload.message.sender_type === 'agent') return;

        showNotification('Pesan baru', payload.message.content.slice(0, 120));
    });

    useEcho<TicketChangedPayload>(channel, 'TicketChanged', (payload) => {
        showNotification(`Tiket #${payload.ticket_id}`, `${payload.subject} · ${payload.status}`);
    });

    return null;
}
