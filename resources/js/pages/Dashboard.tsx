import { Head, Link } from '@inertiajs/react';
import {
    AlertTriangle,
    ArrowRight,
    CheckCircle2,
    CircleDot,
    Clock,
    MessagesSquare,
    Plus,
    Ticket as TicketIcon,
} from 'lucide-react';
import type { ReactNode } from 'react';

import { PriorityBadge, TicketStatusBadge } from '../components/badges';
import PageHeader from '../components/page-header';
import { Alert, AlertDescription, AlertTitle } from '../components/ui/alert';
import { Badge } from '../components/ui/badge';
import { Button } from '../components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '../components/ui/card';
import AppLayout from '../layouts/AppLayout';
import type { PilotUser, Ticket } from '../types';

interface Props {
    user: PilotUser;
    tickets_count: number;
    chats_count: number;
    open_count: number;
    in_progress_count: number;
    resolved_count: number;
    closed_count: number;
    breached_count: number;
    recent_tickets: Ticket[];
}

export default function Dashboard({
    user,
    tickets_count,
    chats_count,
    open_count,
    in_progress_count,
    resolved_count,
    closed_count,
    breached_count,
    recent_tickets,
}: Props) {
    return (
        <AppLayout>
            <Head title="Dashboard — Help Desk" />

            <PageHeader
                title={`Halo, ${user.name}`}
                description="Ringkasan aktivitas dukungan Anda hari ini."
                action={
                    <Badge variant="secondary" className="capitalize">
                        {user.role}
                    </Badge>
                }
            />

            {breached_count > 0 && (
                <Alert variant="destructive" className="mb-4">
                    <AlertTriangle />
                    <AlertTitle>{breached_count} tiket melewati SLA</AlertTitle>
                    <AlertDescription>
                        Periksa tiket berprioritas tinggi yang belum diselesaikan.{' '}
                        <Link href="/tickets" className="font-medium underline underline-offset-4">
                            Buka inbox
                        </Link>
                    </AlertDescription>
                </Alert>
            )}

            <div className="grid grid-cols-2 gap-3 lg:grid-cols-4">
                <StatCard
                    label="Terbuka"
                    value={open_count}
                    icon={<CircleDot />}
                    tone="warning"
                    href="/tickets?status=open"
                />
                <StatCard
                    label="Diproses"
                    value={in_progress_count}
                    icon={<Clock />}
                    tone="primary"
                    href="/tickets?status=in_progress"
                />
                <StatCard
                    label="Selesai"
                    value={resolved_count}
                    icon={<CheckCircle2 />}
                    tone="success"
                    href="/tickets?status=resolved"
                />
                <StatCard
                    label="Ditutup"
                    value={closed_count}
                    icon={<TicketIcon />}
                    tone="muted"
                    href="/tickets?inbox=closed"
                />
            </div>

            <div className="mt-3 grid gap-3 sm:grid-cols-2">
                <Card className="flex-row items-center justify-between px-4 py-3">
                    <div>
                        <p className="text-xs font-medium text-muted-foreground">Total tiket</p>
                        <p className="text-2xl font-semibold tracking-tight">{tickets_count}</p>
                    </div>
                    <Button variant="ghost" size="sm" asChild>
                        <Link href="/tickets">
                            Lihat semua <ArrowRight />
                        </Link>
                    </Button>
                </Card>
                <Card className="flex-row items-center justify-between px-4 py-3">
                    <div>
                        <p className="text-xs font-medium text-muted-foreground">Percakapan chat</p>
                        <p className="text-2xl font-semibold tracking-tight">{chats_count}</p>
                    </div>
                    <Button variant="ghost" size="sm" asChild>
                        <Link href="/chat">
                            Buka chat <ArrowRight />
                        </Link>
                    </Button>
                </Card>
            </div>

            <div className="mt-6 flex flex-wrap gap-2">
                <Button asChild>
                    <Link href="/tickets/create">
                        <Plus />
                        Tiket baru
                    </Link>
                </Button>
                <Button variant="outline" asChild>
                    <Link href="/chat">
                        <MessagesSquare />
                        Mulai percakapan
                    </Link>
                </Button>
            </div>

            <Card className="mt-6 gap-3">
                <CardHeader className="flex-row items-center justify-between">
                    <div className="space-y-1">
                        <CardTitle>Tiket terbaru</CardTitle>
                        <CardDescription>5 tiket yang terakhir diperbarui.</CardDescription>
                    </div>
                    <Button variant="ghost" size="sm" asChild>
                        <Link href="/tickets">Inbox</Link>
                    </Button>
                </CardHeader>
                <CardContent className="space-y-1">
                    {recent_tickets.length === 0 ? (
                        <p className="py-4 text-sm text-muted-foreground">Belum ada tiket.</p>
                    ) : (
                        recent_tickets.map((ticket) => (
                            <Link
                                key={ticket.id}
                                href={`/tickets/${ticket.id}`}
                                className="flex flex-wrap items-center gap-2 rounded-md px-2 py-2 text-sm transition-colors hover:bg-accent"
                            >
                                <span className="text-muted-foreground">#{ticket.id}</span>
                                <span className="min-w-0 flex-1 truncate font-medium">{ticket.subject}</span>
                                <PriorityBadge priority={ticket.priority} />
                                <TicketStatusBadge status={ticket.status} />
                            </Link>
                        ))
                    )}
                </CardContent>
            </Card>
        </AppLayout>
    );
}

function StatCard({
    label,
    value,
    icon,
    tone,
    href,
}: {
    label: string;
    value: number;
    icon: ReactNode;
    tone: 'warning' | 'primary' | 'success' | 'muted';
    href: string;
}) {
    const toneClass = {
        warning: 'text-warning bg-warning/10',
        primary: 'text-primary bg-primary/10',
        success: 'text-success bg-success/10',
        muted: 'text-muted-foreground bg-muted',
    }[tone];

    return (
        <Link href={href}>
            <Card className="h-full gap-2 px-4 py-3 transition-colors hover:border-primary/50">
                <span className={`flex size-8 items-center justify-center rounded-md [&_svg]:size-4 ${toneClass}`}>
                    {icon}
                </span>
                <span className="text-2xl font-semibold tracking-tight">{value}</span>
                <span className="text-xs font-medium text-muted-foreground">{label}</span>
            </Card>
        </Link>
    );
}
