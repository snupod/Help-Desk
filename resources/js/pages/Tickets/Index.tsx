import { Head, Link } from '@inertiajs/react';

import AppLayout from '../../layouts/AppLayout';
import { priorityLabel, ticketStatusLabel, type Ticket } from '../../types';

interface Props {
    tickets: Ticket[];
}

export default function Index({ tickets }: Props) {
    return (
        <AppLayout>
            <Head title="Tiket — HelpDesk Pilot" />
            <div className="flex items-center justify-between">
                <h1 className="text-2xl font-bold">Tiket</h1>
                <Link
                    href="/tickets/create"
                    className="rounded-lg bg-blue-600 px-4 py-2 text-sm font-semibold text-white hover:bg-blue-700"
                >
                    Tiket baru
                </Link>
            </div>

            {tickets.length === 0 ? (
                <p className="mt-6 text-slate-500">Belum ada tiket.</p>
            ) : (
                <ul className="mt-6 space-y-3">
                    {tickets.map((ticket) => (
                        <li key={ticket.id}>
                            <Link
                                href={`/tickets/${ticket.id}`}
                                className="block rounded-xl border border-slate-200 bg-white p-4 shadow-sm hover:border-blue-400 dark:border-slate-800 dark:bg-slate-900"
                            >
                                <span className="font-semibold">
                                    #{ticket.id} — {ticket.subject}
                                </span>
                                <span className="mt-1 block text-sm text-slate-500">
                                    {ticket.category} · {ticketStatusLabel[ticket.status]} · Prioritas{' '}
                                    {priorityLabel[ticket.priority]}
                                </span>
                            </Link>
                        </li>
                    ))}
                </ul>
            )}
        </AppLayout>
    );
}
