import { Head } from '@inertiajs/react';
import { AlertTriangle, BarChart3, Star, Ticket, Users } from 'lucide-react';
import type { ReactNode } from 'react';

import PageHeader from '../../components/page-header';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '../../components/ui/card';
import AppLayout from '../../layouts/AppLayout';
import { cn } from '../../lib/utils';
import type { AgentLoad, CountRow, DailyCount } from '../../types';

interface Props {
    total: number;
    by_status: CountRow[];
    by_priority: CountRow[];
    daily: DailyCount[];
    average_rating: number | null;
    breached: number;
    agent_load: AgentLoad[];
}

export default function Index({ total, by_status, by_priority, daily, average_rating, breached, agent_load }: Props) {
    const open = by_status[0]?.count ?? 0;
    const maxDaily = Math.max(1, ...daily.map((day) => day.count));
    const maxAgent = Math.max(1, ...agent_load.map((agent) => agent.open));

    return (
        <AppLayout>
            <Head title="Laporan — Help Desk" />

            <PageHeader title="Laporan" description="Volume tiket, kualitas layanan, dan beban agen." />

            <div className="grid grid-cols-2 gap-3 lg:grid-cols-4">
                <Stat label="Total tiket" value={String(total)} icon={<Ticket />} tone="primary" />
                <Stat label="Tiket terbuka" value={String(open)} icon={<BarChart3 />} tone="warning" />
                <Stat
                    label="Rata-rata rating"
                    value={average_rating === null ? '—' : average_rating.toFixed(1)}
                    icon={<Star />}
                    tone="success"
                />
                <Stat label="SLA terlampaui" value={String(breached)} icon={<AlertTriangle />} tone="destructive" />
            </div>

            <div className="mt-6 grid gap-6 lg:grid-cols-2">
                <Card>
                    <CardHeader>
                        <CardTitle>Per status</CardTitle>
                        <CardDescription>Distribusi seluruh tiket.</CardDescription>
                    </CardHeader>
                    <CardContent className="space-y-4">
                        {by_status.map((row) => (
                            <Breakdown key={row.label} row={row} max={Math.max(1, total)} tone="bg-primary" />
                        ))}
                    </CardContent>
                </Card>

                <Card>
                    <CardHeader>
                        <CardTitle>Per prioritas</CardTitle>
                        <CardDescription>Prioritas yang saat ini tercatat.</CardDescription>
                    </CardHeader>
                    <CardContent className="space-y-4">
                        {by_priority.map((row) => (
                            <Breakdown
                                key={row.label}
                                row={row}
                                max={Math.max(1, total)}
                                tone={
                                    row.label === 'Tinggi'
                                        ? 'bg-destructive'
                                        : row.label === 'Sedang'
                                          ? 'bg-warning'
                                          : 'bg-muted-foreground'
                                }
                            />
                        ))}
                    </CardContent>
                </Card>
            </div>

            <Card className="mt-6">
                <CardHeader>
                    <CardTitle>Tiket masuk · 14 hari terakhir</CardTitle>
                    <CardDescription>Jumlah tiket yang dibuat per hari.</CardDescription>
                </CardHeader>
                <CardContent>
                    <div className="flex h-44 items-end gap-2">
                        {daily.map((day) => (
                            <div
                                key={day.date}
                                className="flex h-full flex-1 flex-col items-center justify-end gap-1.5"
                            >
                                <span className="text-xs font-medium text-muted-foreground">{day.count}</span>
                                <div
                                    className="w-full rounded-t-md bg-primary/80 transition-all hover:bg-primary"
                                    style={{
                                        height: `${(day.count / maxDaily) * 100}%`,
                                        minHeight: day.count > 0 ? '6px' : '2px',
                                    }}
                                    title={`${day.date}: ${day.count} tiket`}
                                />
                                <span className="text-[10px] text-muted-foreground">
                                    {new Date(`${day.date}T00:00:00`).toLocaleDateString('id-ID', {
                                        day: 'numeric',
                                        month: 'short',
                                    })}
                                </span>
                            </div>
                        ))}
                    </div>
                </CardContent>
            </Card>

            <Card className="mt-6">
                <CardHeader>
                    <CardTitle className="flex items-center gap-2">
                        <Users className="size-4" />
                        Beban agen
                    </CardTitle>
                    <CardDescription>Tiket terbuka/diproses yang ditugaskan ke tiap agen.</CardDescription>
                </CardHeader>
                <CardContent className="space-y-4">
                    {agent_load.length === 0 ? (
                        <p className="text-sm text-muted-foreground">Belum ada agen.</p>
                    ) : (
                        agent_load.map((agent, index) => (
                            <div key={`${agent.name}-${index}`} className="space-y-1.5">
                                <div className="flex items-center justify-between text-sm">
                                    <span className="font-medium">{agent.name}</span>
                                    <span className="text-muted-foreground">{agent.open} tiket</span>
                                </div>
                                <div className="h-2 overflow-hidden rounded-full bg-muted">
                                    <div
                                        className="h-full rounded-full bg-primary"
                                        style={{ width: `${(agent.open / maxAgent) * 100}%` }}
                                    />
                                </div>
                            </div>
                        ))
                    )}
                </CardContent>
            </Card>
        </AppLayout>
    );
}

function Stat({
    label,
    value,
    icon,
    tone,
}: {
    label: string;
    value: string;
    icon: ReactNode;
    tone: 'primary' | 'warning' | 'success' | 'destructive';
}) {
    const toneClass = {
        primary: 'text-primary bg-primary/10',
        warning: 'text-warning bg-warning/10',
        success: 'text-success bg-success/10',
        destructive: 'text-destructive bg-destructive/10',
    }[tone];

    return (
        <Card className="gap-2 px-4 py-3">
            <span className={cn('flex size-8 items-center justify-center rounded-md [&_svg]:size-4', toneClass)}>
                {icon}
            </span>
            <span className="text-2xl font-semibold tracking-tight">{value}</span>
            <span className="text-xs font-medium text-muted-foreground">{label}</span>
        </Card>
    );
}

function Breakdown({ row, max, tone }: { row: CountRow; max: number; tone: string }) {
    return (
        <div className="space-y-1.5">
            <div className="flex items-center justify-between text-sm">
                <span className="font-medium">{row.label}</span>
                <span className="text-muted-foreground">{row.count}</span>
            </div>
            <div className="h-2 overflow-hidden rounded-full bg-muted">
                <div className={cn('h-full rounded-full', tone)} style={{ width: `${(row.count / max) * 100}%` }} />
            </div>
        </div>
    );
}
