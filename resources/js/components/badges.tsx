import { Badge } from './ui/badge';
import { conversationStatusLabel, priorityLabel, ticketStatusLabel, type Conversation, type Ticket } from '../types';

export function TicketStatusBadge({ status }: { status: Ticket['status'] }) {
    const variant = status === 'open' ? 'warning' : status === 'in_progress' ? 'default' : 'success';

    return <Badge variant={variant}>{ticketStatusLabel[status]}</Badge>;
}

export function PriorityBadge({ priority }: { priority: Ticket['priority'] }) {
    const variant = priority === 'high' ? 'destructive' : priority === 'medium' ? 'warning' : 'secondary';

    return <Badge variant={variant}>{priorityLabel[priority]}</Badge>;
}

export function ConversationStatusBadge({ status }: { status: Conversation['status'] }) {
    const variant =
        status === 'bot' ? 'secondary' : status === 'waiting' ? 'warning' : status === 'active' ? 'default' : 'outline';

    return <Badge variant={variant}>{conversationStatusLabel[status]}</Badge>;
}
