import { Head } from '@inertiajs/react';
import { CheckCircle2, MessageCircle, Plug, XCircle } from 'lucide-react';
import type { ReactNode } from 'react';

import EmptyState from '../../components/empty-state';
import PageHeader from '../../components/page-header';
import { Badge } from '../../components/ui/badge';
import { Card, CardContent, CardHeader, CardTitle } from '../../components/ui/card';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '../../components/ui/table';
import AppLayout from '../../layouts/AppLayout';
import { cn } from '../../lib/utils';
import type { IntegrationLog } from '../../types';

interface Props {
    logs: IntegrationLog[];
    whatsapp_webhook: boolean;
    whatsapp_sending: boolean;
    discord_configured: boolean;
    discord_notifications: boolean;
    discord_bot: boolean;
}

const providerLabel: Record<IntegrationLog['provider'], string> = {
    whatsapp: 'WhatsApp',
    discord: 'Discord',
};

const statusLabel: Record<IntegrationLog['status'], string> = {
    received: 'Diterima',
    processed: 'Diproses',
    ignored: 'Diabaikan',
    sent: 'Terkirim',
    failed: 'Gagal',
};

function formatDate(value: string) {
    return new Date(value).toLocaleString('id-ID', {
        day: '2-digit',
        month: 'short',
        hour: '2-digit',
        minute: '2-digit',
        second: '2-digit',
    });
}

function StatusBadge({ status }: { status: IntegrationLog['status'] }) {
    const variant =
        status === 'failed'
            ? 'destructive'
            : status === 'sent' || status === 'processed'
              ? 'success'
              : status === 'received'
                ? 'warning'
                : 'secondary';

    return <Badge variant={variant}>{statusLabel[status]}</Badge>;
}

function CheckRow({ ok, children }: { ok: boolean; children: ReactNode }) {
    return (
        <li className="flex items-start gap-2 text-sm">
            {ok ? (
                <CheckCircle2 className="mt-0.5 size-4 shrink-0 text-success" />
            ) : (
                <XCircle className="mt-0.5 size-4 shrink-0 text-muted-foreground" />
            )}
            <span className={cn(!ok && 'text-muted-foreground')}>{children}</span>
        </li>
    );
}

export default function Index({
    logs,
    whatsapp_webhook,
    whatsapp_sending,
    discord_configured,
    discord_notifications,
    discord_bot,
}: Props) {
    return (
        <AppLayout>
            <Head title="Integrasi — Help Desk" />

            <PageHeader
                title="Integrasi"
                description="Kanal masuk WhatsApp & Discord beserta jejak aktivitas webhook."
            />

            <div className="grid gap-4 md:grid-cols-2">
                <Card>
                    <CardHeader className="flex-row items-center justify-between gap-3">
                        <CardTitle className="flex items-center gap-2">
                            <span className="flex size-9 items-center justify-center rounded-lg bg-success/10 text-success">
                                <MessageCircle className="size-4" />
                            </span>
                            WhatsApp
                        </CardTitle>
                        <Badge variant={whatsapp_webhook && whatsapp_sending ? 'success' : 'secondary'}>
                            {whatsapp_webhook && whatsapp_sending ? 'Siap' : 'Belum lengkap'}
                        </Badge>
                    </CardHeader>
                    <CardContent>
                        <ul className="space-y-2">
                            <CheckRow ok={whatsapp_webhook}>Webhook masuk (verify token + app secret)</CheckRow>
                            <CheckRow ok={whatsapp_sending}>Kirim pesan (access token + phone number id)</CheckRow>
                        </ul>
                        <p className="mt-4 rounded-md bg-muted px-3 py-2 font-mono text-xs text-muted-foreground">
                            POST /webhooks/whatsapp
                        </p>
                    </CardContent>
                </Card>

                <Card>
                    <CardHeader className="flex-row items-center justify-between gap-3">
                        <CardTitle className="flex items-center gap-2">
                            <span className="flex size-9 items-center justify-center rounded-lg bg-primary/10 text-primary">
                                <Plug className="size-4" />
                            </span>
                            Discord
                        </CardTitle>
                        <Badge variant={discord_configured ? 'success' : 'secondary'}>
                            {discord_configured ? 'Siap' : 'Belum dikonfigurasi'}
                        </Badge>
                    </CardHeader>
                    <CardContent>
                        <ul className="space-y-2">
                            <CheckRow ok={discord_configured}>Interaksi masuk (public key)</CheckRow>
                            <CheckRow ok={discord_bot}>Bot mengirim pesan (bot token)</CheckRow>
                            <CheckRow ok={discord_notifications}>Notifikasi tiket (webhook URL)</CheckRow>
                        </ul>
                        <p className="mt-4 rounded-md bg-muted px-3 py-2 font-mono text-xs text-muted-foreground">
                            POST /webhooks/discord
                        </p>
                    </CardContent>
                </Card>
            </div>

            <div className="mt-8">
                <div className="mb-3 flex items-center justify-between">
                    <h2 className="font-semibold">Log integrasi terbaru</h2>
                    <span className="text-sm text-muted-foreground">{logs.length} entri</span>
                </div>

                {logs.length === 0 ? (
                    <EmptyState
                        icon={<Plug />}
                        title="Belum ada log"
                        description="Setiap webhook masuk dan pesan keluar akan tercatat di sini."
                    />
                ) : (
                    <Card className="overflow-hidden py-0">
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead className="pl-6">Waktu</TableHead>
                                    <TableHead>Provider</TableHead>
                                    <TableHead>Arah</TableHead>
                                    <TableHead>Event</TableHead>
                                    <TableHead>Status</TableHead>
                                    <TableHead className="pr-6">Detail</TableHead>
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {logs.map((log) => (
                                    <TableRow key={log.id}>
                                        <TableCell className="pl-6 whitespace-nowrap text-muted-foreground">
                                            {formatDate(log.created_at)}
                                        </TableCell>
                                        <TableCell>
                                            <Badge variant={log.provider === 'whatsapp' ? 'success' : 'default'}>
                                                {providerLabel[log.provider]}
                                            </Badge>
                                        </TableCell>
                                        <TableCell className="text-muted-foreground">
                                            {log.direction === 'inbound' ? 'Masuk' : 'Keluar'}
                                        </TableCell>
                                        <TableCell className="font-mono text-xs">{log.event}</TableCell>
                                        <TableCell>
                                            <StatusBadge status={log.status} />
                                        </TableCell>
                                        <TableCell
                                            className="max-w-[280px] truncate pr-6 font-mono text-xs text-muted-foreground"
                                            title={log.error ?? log.external_id ?? undefined}
                                        >
                                            {log.error ?? log.external_id ?? '—'}
                                        </TableCell>
                                    </TableRow>
                                ))}
                            </TableBody>
                        </Table>
                    </Card>
                )}
            </div>
        </AppLayout>
    );
}
