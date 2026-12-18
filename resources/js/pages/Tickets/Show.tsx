import { Head, useForm, usePage } from '@inertiajs/react';
import type { FormEvent } from 'react';

import AppLayout from '../../layouts/AppLayout';
import { priorityLabel, ticketStatusLabel, type PilotUser, type Ticket } from '../../types';

interface Props {
    ticket: Ticket;
}

export default function Show({ ticket }: Props) {
    const page = usePage<{ user: PilotUser | null }>();
    const user = page.props.user;
    const isStaff = user?.role === 'agent' || user?.role === 'admin';

    const form = useForm({ status: ticket.status, priority: ticket.priority });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post(`/tickets/${ticket.id}`);
    }

    return (
        <AppLayout>
            <Head title={`Tiket #${ticket.id} — HelpDesk Pilot`} />
            <h1 className="text-2xl font-bold">
                #{ticket.id} — {ticket.subject}
            </h1>
            <p className="mt-1 text-sm text-slate-500">
                {ticket.category} · {ticketStatusLabel[ticket.status]} · Prioritas {priorityLabel[ticket.priority]}
            </p>

            <div className="mt-6 rounded-2xl border border-slate-200 bg-white p-5 shadow-sm dark:border-slate-800 dark:bg-slate-900">
                <p className="whitespace-pre-wrap">{ticket.description}</p>
            </div>

            {isStaff && (
                <form
                    onSubmit={submit}
                    className="mt-6 max-w-xl rounded-2xl border border-slate-200 bg-white p-5 shadow-sm dark:border-slate-800 dark:bg-slate-900"
                >
                    <h2 className="font-semibold">Ubah status & prioritas (staf)</h2>
                    <div className="mt-4 grid gap-4 sm:grid-cols-2">
                        <div>
                            <label className="block text-sm font-medium" htmlFor="status">
                                Status
                            </label>
                            <select
                                id="status"
                                value={form.data.status}
                                onChange={(event) => form.setData('status', event.target.value as Ticket['status'])}
                                className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2 dark:border-slate-700 dark:bg-slate-800"
                            >
                                <option value="open">Terbuka</option>
                                <option value="in_progress">Diproses</option>
                                <option value="resolved">Selesai</option>
                                <option value="closed">Ditutup</option>
                            </select>
                        </div>
                        <div>
                            <label className="block text-sm font-medium" htmlFor="priority">
                                Prioritas
                            </label>
                            <select
                                id="priority"
                                value={form.data.priority}
                                onChange={(event) => form.setData('priority', event.target.value as Ticket['priority'])}
                                className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2 dark:border-slate-700 dark:bg-slate-800"
                            >
                                <option value="low">Rendah</option>
                                <option value="medium">Sedang</option>
                                <option value="high">Tinggi</option>
                            </select>
                        </div>
                    </div>
                    <button
                        type="submit"
                        disabled={form.processing}
                        className="mt-4 rounded-lg bg-blue-600 px-4 py-2 text-sm font-semibold text-white hover:bg-blue-700 disabled:opacity-60"
                    >
                        Simpan perubahan
                    </button>
                </form>
            )}
        </AppLayout>
    );
}
