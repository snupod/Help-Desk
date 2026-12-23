import { Clock } from 'lucide-react';

import { Badge } from './ui/badge';
import type { Ticket } from '../types';

const SLA_HOURS: Record<Ticket['priority'], { warn: number; due: number }> = {
    high: { warn: 3, due: 4 },
    medium: { warn: 20, due: 24 },
    low: { warn: 60, due: 72 },
};

export function slaDueAt(ticket: Ticket) {
    return new Date(new Date(ticket.created_at).getTime() + SLA_HOURS[ticket.priority].due * 3_600_000);
}

export default function SlaBadge({ ticket }: { ticket: Ticket }) {
    if (ticket.sla_breached_at) {
        return <Badge variant="destructive">SLA terlampaui</Badge>;
    }

    if (ticket.resolved_at) {
        return <Badge variant="success">Tenggat terpenuhi</Badge>;
    }

    const hoursLeft = (slaDueAt(ticket).getTime() - Date.now()) / 3_600_000;

    if (hoursLeft <= 0) {
        return <Badge variant="destructive">Lewat tenggat</Badge>;
    }

    return (
        <Badge variant={hoursLeft < 8 ? 'warning' : 'secondary'}>
            <Clock />±{Math.max(1, Math.round(hoursLeft))} jam
        </Badge>
    );
}
