import { Head, Link, router } from '@inertiajs/react';
import { ChevronRight, Inbox, Plus, Search, X } from 'lucide-react';
import { useEffect, useState } from 'react';
import type { FormEvent } from 'react';

import { PriorityBadge, TicketStatusBadge } from '../../components/badges';
import EmptyState from '../../components/empty-state';
import PageHeader from '../../components/page-header';
import SlaBadge from '../../components/sla-badge';
import { Button } from '../../components/ui/button';
import { Card } from '../../components/ui/card';
import { Input } from '../../components/ui/input';
import { Select } from '../../components/ui/select';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '../../components/ui/table';
import AppLayout from '../../layouts/AppLayout';
import { cn } from '../../lib/utils';
import type { PilotUser, Ticket, TicketCounts, TicketFilters } from '../../types';
import { useListStream } from '../../use-list-stream';

interface Props {
    tickets: Ticket[];
    filters: TicketFilters;
    counts: TicketCounts;
    agents: PilotUser[];
}

const LIST_PROPS = ['tickets', 'counts'];

function formatDate(value: string) {
    return new Date(value).toLocaleDateString('id-ID', { day: 'numeric', month: 'short', year: 'numeric' });
}

export default function Index({ tickets, filters, counts, agents }: Props) {
    useListStream('/stream/tickets', LIST_PROPS);

    const [search, setSearch] = useState(filters.q ?? '');
    const activeInbox = filters.inbox ?? 'all';

    useEffect(() => {
        setSearch(filters.q ?? '');
    }, [filters.q]);

    const inboxTabs = [
        { value: 'all', label: 'Semua', count: counts.all },
        { value: 'mine', label: 'Punya saya', count: counts.mine },
        { value: 'unassigned', label: 'Belum ditugaskan', count: counts.unassigned },
        { value: 'closed', label: 'Ditutup', count: counts.closed },
    ] as const;

    const hasFilters =
        Boolean(search) ||
        Boolean(filters.status) ||
        Boolean(filters.priority) ||
        (activeInbox !== 'all' && activeInbox !== undefined);

    function apply(overrides: Partial<Record<'q' | 'status' | 'priority' | 'inbox', string | undefined>>) {
        const params = {
            q: search || undefined,
            status: filters.status ?? undefined,
            priority: filters.priority ?? undefined,
            inbox: activeInbox === 'all' ? undefined : activeInbox,
            ...overrides,
        };

        router.get('/tickets', params, { preserveState: true, preserveScroll: true, replace: true });
    }

    function submitSearch(event: FormEvent) {
        event.preventDefault();
        apply({ q: search || undefined });
    }

    return (
        <AppLayout>
            <Head title="Tiket — Help Desk" />

            <PageHeader
                title="Inbox tiket"
                description="Semua permintaan dukungan yang bisa Anda akses."
                action={
                    <Button asChild>
                        <Link href="/tickets/create">
                            <Plus />
                            Tiket baru
                        </Link>
                    </Button>
                }
            />

            <div className="mb-4 grid grid-cols-2 gap-3 sm:grid-cols-4">
                <SummaryTile label="Terbuka" value={counts.open} tone="warning" />
                <SummaryTile label="Diproses" value={counts.in_progress} tone="primary" />
                <SummaryTile label="Selesai" value={counts.resolved} tone="success" />
                <SummaryTile label="Ditutup" value={counts.closed} tone="muted" />
            </div>

            <Card className="mb-4 gap-4 p-4">
                <div className="flex flex-wrap items-center gap-1">
                    {inboxTabs.map((tab) => (
                        <button
                            key={tab.value}
                            type="button"
                            onClick={() => apply({ inbox: tab.value === 'all' ? undefined : tab.value })}
                            className={cn(
                                'inline-flex items-center gap-1.5 rounded-md px-3 py-1.5 text-sm font-medium transition-colors',
                                activeInbox === tab.value
                                    ? 'bg-primary text-primary-foreground'
                                    : 'text-muted-foreground hover:bg-accent hover:text-accent-foreground',
                            )}
                        >
                            {tab.label}
                            <span className="text-xs opacity-80">{tab.count}</span>
                        </button>
                    ))}
                </div>

                <div className="flex flex-wrap items-center gap-2">
                    <form onSubmit={submitSearch} className="relative min-w-48 flex-1">
                        <Search className="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground" />
                        <Input
                            value={search}
                            onChange={(event) => setSearch(event.target.value)}
                            placeholder="Cari subjek atau uraian…"
                            className="pl-8"
                        />
                    </form>

                    <Select
                        value={filters.status ?? ''}
                        onChange={(event) => apply({ status: event.target.value || undefined })}
                        className="w-auto min-w-32"
                    >
                        <option value="">Semua status</option>
                        <option value="open">Terbuka</option>
                        <option value="in_progress">Diproses</option>
                        <option value="resolved">Selesai</option>
                        <option value="closed">Ditutup</option>
                    </Select>

                    <Select
                        value={filters.priority ?? ''}
                        onChange={(event) => apply({ priority: event.target.value || undefined })}
                        className="w-auto min-w-32"
                    >
                        <option value="">Semua prioritas</option>
                        <option value="high">Tinggi</option>
                        <option value="medium">Sedang</option>
                        <option value="low">Rendah</option>
                    </Select>

                    {hasFilters && (
                        <Button
                            variant="ghost"
                            size="sm"
                            onClick={() => {
                                setSearch('');
                                router.get(
                                    '/tickets',
                                    {},
                                    { preserveState: true, preserveScroll: true, replace: true },
                                );
                            }}
                        >
                            <X />
                            Reset
                        </Button>
                    )}
                </div>
            </Card>

            {tickets.length === 0 ? (
                <EmptyState
                    icon={<Inbox />}
                    title="Tidak ada tiket"
                    description="Tidak ada tiket yang cocok dengan filter ini."
                    action={
                        <Button asChild variant="outline">
                            <Link href="/tickets/create">Buat tiket baru</Link>
                        </Button>
                    }
                />
            ) : (
                <Card className="overflow-hidden py-0">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead className="pl-6">Tiket</TableHead>
                                <TableHead>Prioritas</TableHead>
                                <TableHead>Status</TableHead>
                                <TableHead className="hidden sm:table-cell">Agen</TableHead>
                                <TableHead className="hidden md:table-cell">SLA</TableHead>
                                <TableHead className="hidden pr-6 text-right lg:table-cell">Diperbarui</TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {tickets.map((ticket) => (
                                <TableRow key={ticket.id}>
                                    <TableCell className="pl-6 whitespace-normal">
                                        <Link
                                            href={`/tickets/${ticket.id}`}
                                            className="group flex items-center gap-1 font-medium hover:text-primary"
                                        >
                                            <span className="text-muted-foreground">#{ticket.id}</span>
                                            <span className="line-clamp-1">{ticket.subject}</span>
                                            <ChevronRight className="size-4 shrink-0 opacity-0 transition-opacity group-hover:opacity-100" />
                                        </Link>
                                    </TableCell>
                                    <TableCell>
                                        <PriorityBadge priority={ticket.priority} />
                                    </TableCell>
                                    <TableCell>
                                        <TicketStatusBadge status={ticket.status} />
                                    </TableCell>
                                    <TableCell className="hidden text-muted-foreground sm:table-cell">
                                        {agents.find((agent) => agent.id === ticket.agent_id)?.name ?? '—'}
                                    </TableCell>
                                    <TableCell className="hidden md:table-cell">
                                        <SlaBadge ticket={ticket} />
                                    </TableCell>
                                    <TableCell className="hidden pr-6 text-right text-muted-foreground lg:table-cell">
                                        {formatDate(ticket.updated_at)}
                                    </TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </Table>
                </Card>
            )}
        </AppLayout>
    );
}

function SummaryTile({
    label,
    value,
    tone,
}: {
    label: string;
    value: number;
    tone: 'warning' | 'primary' | 'success' | 'muted';
}) {
    const toneClass = {
        warning: 'text-warning',
        primary: 'text-primary',
        success: 'text-success',
        muted: 'text-muted-foreground',
    }[tone];

    return (
        <Card className="gap-1 px-4 py-3">
            <span className="text-xs font-medium text-muted-foreground">{label}</span>
            <span className={cn('text-2xl font-semibold tracking-tight', toneClass)}>{value}</span>
        </Card>
    );
}
