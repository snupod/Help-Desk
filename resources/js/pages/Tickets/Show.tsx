import { Head, Link, router, useForm, usePage } from '@inertiajs/react';
import {
    ArrowLeft,
    ArrowUpDown,
    Clock,
    History,
    MessageSquare,
    Plus,
    RefreshCw,
    Star,
    TicketPlus,
    TriangleAlert,
    UserRoundCheck,
    X,
} from 'lucide-react';
import type { FormEvent, ReactNode } from 'react';
import { useEffect, useState } from 'react';

import { PriorityBadge, TicketStatusBadge } from '../../components/badges';
import SlaBadge, { slaDueAt } from '../../components/sla-badge';
import { Avatar, AvatarFallback } from '../../components/ui/avatar';
import { Badge } from '../../components/ui/badge';
import { Button } from '../../components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '../../components/ui/card';
import { Label } from '../../components/ui/label';
import { Input } from '../../components/ui/input';
import { Select } from '../../components/ui/select';
import { Textarea } from '../../components/ui/textarea';
import AppLayout from '../../layouts/AppLayout';
import { cn } from '../../lib/utils';
import type { CannedResponse, PilotUser, Tag, Ticket, TicketEvent, TicketEventKind, TicketReply } from '../../types';

interface Props {
    ticket: Ticket;
    replies: TicketReply[];
    events: TicketEvent[];
    agents: PilotUser[];
    tags: Tag[];
    canned_responses: CannedResponse[];
}

const eventLabel: Record<TicketEventKind, string> = {
    created: 'Tiket dibuat',
    status_changed: 'Status diubah',
    priority_changed: 'Prioritas diubah',
    assigned: 'Agen ditugaskan',
    sla_warning: 'Peringatan SLA',
    sla_breached: 'SLA terlampaui',
    rated: 'Diberi rating',
    replied: 'Balasan ditambahkan',
};

const eventIcon: Record<TicketEventKind, ReactNode> = {
    created: <TicketPlus className="size-4" />,
    status_changed: <RefreshCw className="size-4" />,
    priority_changed: <ArrowUpDown className="size-4" />,
    assigned: <UserRoundCheck className="size-4" />,
    sla_warning: <Clock className="size-4" />,
    sla_breached: <TriangleAlert className="size-4" />,
    rated: <Star className="size-4" />,
    replied: <MessageSquare className="size-4" />,
};

const channelLabel: Record<Ticket['channel'], string> = {
    web: 'Web',
    whatsapp: 'WhatsApp',
    discord: 'Discord',
};

function formatDate(value: string) {
    return new Date(value).toLocaleString('id-ID', {
        day: 'numeric',
        month: 'short',
        year: 'numeric',
        hour: '2-digit',
        minute: '2-digit',
    });
}

function initials(name: string) {
    return name
        .split(' ')
        .filter(Boolean)
        .slice(0, 2)
        .map((part) => part[0]?.toUpperCase())
        .join('');
}

export default function Show({ ticket, replies, events, agents, tags, canned_responses }: Props) {
    const page = usePage<{ user: PilotUser | null }>();
    const user = page.props.user;
    const isStaff = user?.role === 'agent' || user?.role === 'admin';
    const isOwner = user?.id === ticket.customer_id;
    const canRate = isOwner && (ticket.status === 'resolved' || ticket.status === 'closed');

    const [replyMode, setReplyMode] = useState<'public' | 'internal'>('public');

    const properties = useForm({
        status: ticket.status,
        priority: ticket.priority,
        agent_id: ticket.agent_id as number | null,
    });

    const { setData: setPropertyData } = properties;

    useEffect(() => {
        setPropertyData({
            status: ticket.status,
            priority: ticket.priority,
            agent_id: ticket.agent_id,
        });
    }, [ticket.status, ticket.priority, ticket.agent_id, setPropertyData]);

    const reply = useForm({ content: '', is_internal: false });
    const tagForm = useForm({ name: '' });

    function submitProperties(event: FormEvent) {
        event.preventDefault();
        properties.post(`/tickets/${ticket.id}`);
    }

    function submitReply(event: FormEvent) {
        event.preventDefault();
        reply.post(`/tickets/${ticket.id}/replies`, {
            preserveScroll: true,
            onSuccess: () => reply.reset('content'),
        });
    }

    function changeReplyMode(mode: 'public' | 'internal') {
        setReplyMode(mode);
        reply.setData('is_internal', mode === 'internal');
    }

    function submitTag(event: FormEvent) {
        event.preventDefault();
        tagForm.post(`/tickets/${ticket.id}/tags`, {
            preserveScroll: true,
            onSuccess: () => tagForm.reset(),
        });
    }

    const authorName = (id: number | null) => {
        if (id === ticket.customer_id) return `Pelanggan #${ticket.customer_id}`;
        return agents.find((agent) => agent.id === id)?.name ?? (id ? `Pengguna #${id}` : 'Sistem');
    };

    return (
        <AppLayout>
            <Head title={`Tiket #${ticket.id} — Help Desk`} />

            <Link
                href="/tickets"
                className="mb-4 inline-flex items-center gap-1.5 text-sm text-muted-foreground hover:text-foreground"
            >
                <ArrowLeft className="size-4" />
                Kembali ke inbox
            </Link>

            <div className="mb-6 space-y-2">
                <div className="flex flex-wrap items-center gap-2">
                    <h1 className="text-2xl font-semibold tracking-tight">
                        <span className="text-muted-foreground">#{ticket.id}</span> {ticket.subject}
                    </h1>
                    <TicketStatusBadge status={ticket.status} />
                    <PriorityBadge priority={ticket.priority} />
                    <SlaBadge ticket={ticket} />
                </div>
                <p className="text-sm text-muted-foreground">
                    {ticket.category} · {channelLabel[ticket.channel]} · dibuat {formatDate(ticket.created_at)}
                </p>
                {tags.length > 0 && (
                    <div className="flex flex-wrap items-center gap-1.5">
                        {tags.map((tag) => (
                            <Badge key={tag.id} variant="outline">
                                {tag.name}
                            </Badge>
                        ))}
                    </div>
                )}
            </div>

            <div className="grid gap-6 lg:grid-cols-3">
                <div className="space-y-6 lg:col-span-2">
                    <Card className="gap-3">
                        <CardHeader className="flex-row items-center justify-between">
                            <CardTitle className="flex items-center gap-2">
                                <MessageSquare className="size-4" />
                                Percakapan
                            </CardTitle>
                            <span className="text-sm text-muted-foreground">{replies.length + 1} pesan</span>
                        </CardHeader>
                        <CardContent className="divide-y">
                            <ThreadEntry
                                author={`Pelanggan #${ticket.customer_id}`}
                                content={ticket.description}
                                at={ticket.created_at}
                                variant="customer"
                            />
                            {replies.map((entry) => (
                                <ThreadEntry
                                    key={entry.id}
                                    author={authorName(entry.author_id)}
                                    content={entry.content}
                                    at={entry.created_at}
                                    variant={
                                        entry.is_internal
                                            ? 'internal'
                                            : entry.author_id === ticket.customer_id
                                              ? 'customer'
                                              : 'agent'
                                    }
                                />
                            ))}
                        </CardContent>

                        {canRate && (
                            <div className="mx-6 mb-2 rounded-lg border bg-muted/40 p-4">
                                <p className="text-sm font-medium">Seberapa puas Anda dengan penanganan ini?</p>
                                <div className="mt-2 flex items-center gap-1">
                                    {[1, 2, 3, 4, 5].map((value) => (
                                        <button
                                            key={value}
                                            type="button"
                                            aria-label={`Beri rating ${value}`}
                                            onClick={() =>
                                                router.post(
                                                    `/tickets/${ticket.id}/rating`,
                                                    { rating: value },
                                                    { preserveScroll: true },
                                                )
                                            }
                                        >
                                            <Star
                                                className={cn(
                                                    'size-6',
                                                    value <= (ticket.rating ?? 0)
                                                        ? 'fill-warning text-warning'
                                                        : 'text-muted-foreground/50 hover:text-warning',
                                                )}
                                            />
                                        </button>
                                    ))}
                                </div>
                            </div>
                        )}
                    </Card>

                    <Card>
                        <CardHeader>
                            <CardTitle>Tambahkan balasan</CardTitle>
                        </CardHeader>
                        <form onSubmit={submitReply}>
                            <CardContent className="space-y-3">
                                {isStaff && (
                                    <div className="flex gap-1 rounded-lg bg-muted p-1">
                                        <button
                                            type="button"
                                            onClick={() => changeReplyMode('public')}
                                            className={cn(
                                                'flex-1 rounded-md px-3 py-1.5 text-sm font-medium transition-colors',
                                                replyMode === 'public'
                                                    ? 'bg-background shadow-sm'
                                                    : 'text-muted-foreground hover:text-foreground',
                                            )}
                                        >
                                            Balas pelanggan
                                        </button>
                                        <button
                                            type="button"
                                            onClick={() => changeReplyMode('internal')}
                                            className={cn(
                                                'flex-1 rounded-md px-3 py-1.5 text-sm font-medium transition-colors',
                                                replyMode === 'internal'
                                                    ? 'bg-background shadow-sm'
                                                    : 'text-muted-foreground hover:text-foreground',
                                            )}
                                        >
                                            Catatan internal
                                        </button>
                                    </div>
                                )}

                                {canned_responses.length > 0 && (
                                    <Select
                                        value=""
                                        onChange={(event) => {
                                            const template = canned_responses.find(
                                                (response) => String(response.id) === event.target.value,
                                            );
                                            if (template) {
                                                reply.setData('content', template.body);
                                            }
                                        }}
                                    >
                                        <option value="">Pilih template balasan…</option>
                                        {canned_responses.map((response) => (
                                            <option key={response.id} value={response.id}>
                                                {response.title}
                                            </option>
                                        ))}
                                    </Select>
                                )}

                                <Textarea
                                    rows={4}
                                    value={reply.data.content}
                                    onChange={(event) => reply.setData('content', event.target.value)}
                                    placeholder={
                                        replyMode === 'internal'
                                            ? 'Catatan hanya terlihat oleh agen dan admin…'
                                            : 'Tulis balasan untuk pelanggan…'
                                    }
                                    aria-invalid={Boolean(reply.errors.content)}
                                />
                                {reply.errors.content && (
                                    <p className="text-sm text-destructive">{reply.errors.content}</p>
                                )}
                                {replyMode === 'internal' && (
                                    <p className="text-xs text-muted-foreground">
                                        Catatan internal tidak akan ditampilkan kepada pelanggan.
                                    </p>
                                )}
                            </CardContent>
                            <div className="mt-4 flex justify-end px-6">
                                <Button type="submit" disabled={reply.processing || !reply.data.content.trim()}>
                                    {reply.processing
                                        ? 'Mengirim…'
                                        : replyMode === 'internal'
                                          ? 'Simpan catatan'
                                          : 'Kirim balasan'}
                                </Button>
                            </div>
                        </form>
                    </Card>
                </div>

                <aside className="space-y-6">
                    {isStaff && (
                        <Card>
                            <CardHeader>
                                <CardTitle>Properti</CardTitle>
                            </CardHeader>
                            <form onSubmit={submitProperties}>
                                <CardContent className="space-y-4">
                                    <div className="space-y-2">
                                        <Label htmlFor="status">Status</Label>
                                        <Select
                                            id="status"
                                            value={properties.data.status}
                                            onChange={(event) =>
                                                properties.setData('status', event.target.value as Ticket['status'])
                                            }
                                        >
                                            <option value="open">Terbuka</option>
                                            <option value="in_progress">Diproses</option>
                                            <option value="resolved">Selesai</option>
                                            <option value="closed">Ditutup</option>
                                        </Select>
                                    </div>
                                    <div className="space-y-2">
                                        <Label htmlFor="priority">Prioritas</Label>
                                        <Select
                                            id="priority"
                                            value={properties.data.priority}
                                            onChange={(event) =>
                                                properties.setData('priority', event.target.value as Ticket['priority'])
                                            }
                                        >
                                            <option value="low">Rendah</option>
                                            <option value="medium">Sedang</option>
                                            <option value="high">Tinggi</option>
                                        </Select>
                                    </div>
                                    <div className="space-y-2">
                                        <Label htmlFor="agent_id">Agen</Label>
                                        <Select
                                            id="agent_id"
                                            value={properties.data.agent_id ?? ''}
                                            onChange={(event) =>
                                                properties.setData(
                                                    'agent_id',
                                                    event.target.value ? Number(event.target.value) : null,
                                                )
                                            }
                                        >
                                            <option value="">Belum ditugaskan</option>
                                            {agents.map((agent) => (
                                                <option key={agent.id} value={agent.id}>
                                                    {agent.name}
                                                </option>
                                            ))}
                                        </Select>
                                        {properties.errors.agent_id && (
                                            <p className="text-sm text-destructive">{properties.errors.agent_id}</p>
                                        )}
                                    </div>
                                    {(properties.errors.status || properties.errors.priority) && (
                                        <p className="text-sm text-destructive">
                                            {properties.errors.status ?? properties.errors.priority}
                                        </p>
                                    )}
                                    <Button type="submit" className="w-full" disabled={properties.processing}>
                                        {properties.processing ? 'Menyimpan…' : 'Simpan properti'}
                                    </Button>
                                </CardContent>
                            </form>
                        </Card>
                    )}

                    {isStaff && (
                        <Card>
                            <CardHeader>
                                <CardTitle>Tag</CardTitle>
                            </CardHeader>
                            <CardContent className="space-y-3">
                                <div className="flex flex-wrap gap-1.5">
                                    {tags.length === 0 ? (
                                        <p className="text-sm text-muted-foreground">Belum ada tag.</p>
                                    ) : (
                                        tags.map((tag) => (
                                            <Badge key={tag.id} variant="secondary" className="gap-1 pr-1">
                                                {tag.name}
                                                <button
                                                    type="button"
                                                    aria-label={`Hapus tag ${tag.name}`}
                                                    onClick={() =>
                                                        router.delete(`/tickets/${ticket.id}/tags/${tag.id}`, {
                                                            preserveScroll: true,
                                                        })
                                                    }
                                                    className="rounded-full p-0.5 hover:bg-background/60"
                                                >
                                                    <X className="size-3" />
                                                </button>
                                            </Badge>
                                        ))
                                    )}
                                </div>
                                <form onSubmit={submitTag} className="flex gap-2">
                                    <Input
                                        value={tagForm.data.name}
                                        onChange={(event) => tagForm.setData('name', event.target.value)}
                                        placeholder="nama tag"
                                        aria-invalid={Boolean(tagForm.errors.name)}
                                    />
                                    <Button type="submit" variant="outline" size="icon" disabled={tagForm.processing}>
                                        <Plus />
                                    </Button>
                                </form>
                                {tagForm.errors.name && (
                                    <p className="text-sm text-destructive">{tagForm.errors.name}</p>
                                )}
                            </CardContent>
                        </Card>
                    )}

                    <Card>
                        <CardHeader>
                            <CardTitle>Detail</CardTitle>
                        </CardHeader>
                        <CardContent className="space-y-3 text-sm">
                            <DetailRow label="Kategori" value={ticket.category} />
                            <DetailRow label="Kanal" value={channelLabel[ticket.channel]} />
                            <DetailRow label="Pelanggan" value={`#${ticket.customer_id}`} />
                            <DetailRow
                                label="Agen"
                                value={
                                    agents.find((agent) => agent.id === ticket.agent_id)?.name ??
                                    (ticket.agent_id ? `#${ticket.agent_id}` : 'Belum ditugaskan')
                                }
                            />
                            <DetailRow label="Tenggat SLA" value={formatDate(slaDueAt(ticket).toISOString())} />
                            {ticket.resolved_at && <DetailRow label="Selesai" value={formatDate(ticket.resolved_at)} />}
                            {ticket.rating !== null && <DetailRow label="Rating" value={`${ticket.rating} / 5`} />}
                        </CardContent>
                    </Card>

                    <Card>
                        <CardHeader>
                            <CardTitle className="flex items-center gap-2">
                                <History className="size-4" />
                                Riwayat
                            </CardTitle>
                        </CardHeader>
                        <CardContent>
                            {events.length === 0 ? (
                                <p className="text-sm text-muted-foreground">Belum ada aktivitas.</p>
                            ) : (
                                <ol className="space-y-4">
                                    {events.map((event) => (
                                        <li key={event.id} className="flex gap-3">
                                            <span className="mt-0.5 flex size-7 shrink-0 items-center justify-center rounded-full bg-muted text-muted-foreground">
                                                {eventIcon[event.kind]}
                                            </span>
                                            <div className="min-w-0 flex-1">
                                                <p className="text-sm font-medium">{eventLabel[event.kind]}</p>
                                                {(event.old_value || event.new_value) && (
                                                    <p className="truncate text-xs text-muted-foreground">
                                                        {event.old_value ?? '—'} → {event.new_value ?? '—'}
                                                    </p>
                                                )}
                                                <p className="text-xs text-muted-foreground">
                                                    {formatDate(event.created_at)}
                                                </p>
                                            </div>
                                        </li>
                                    ))}
                                </ol>
                            )}
                        </CardContent>
                    </Card>
                </aside>
            </div>
        </AppLayout>
    );
}

function ThreadEntry({
    author,
    content,
    at,
    variant,
}: {
    author: string;
    content: string;
    at: string;
    variant: 'customer' | 'agent' | 'internal';
}) {
    return (
        <div
            className={cn('flex gap-3 py-4 first:pt-0 last:pb-0', variant === 'internal' && 'rounded-lg bg-warning/5')}
        >
            <Avatar className="mt-0.5">
                <AvatarFallback>{initials(author)}</AvatarFallback>
            </Avatar>
            <div className="min-w-0 flex-1">
                <div className="flex flex-wrap items-center gap-2">
                    <span className="text-sm font-medium">{author}</span>
                    {variant === 'customer' && <Badge variant="secondary">Pelanggan</Badge>}
                    {variant === 'internal' && <Badge variant="warning">Catatan internal</Badge>}
                    <span className="text-xs text-muted-foreground">{formatDate(at)}</span>
                </div>
                <p className="mt-1.5 text-sm leading-relaxed whitespace-pre-wrap">{content}</p>
            </div>
        </div>
    );
}

function DetailRow({ label, value }: { label: string; value: string }) {
    return (
        <div className="flex items-center justify-between gap-4">
            <span className="text-muted-foreground">{label}</span>
            <span className="truncate font-medium">{value}</span>
        </div>
    );
}
