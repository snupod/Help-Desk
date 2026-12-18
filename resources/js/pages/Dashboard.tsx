import { Head, Link } from '@inertiajs/react';

import AppLayout from '../layouts/AppLayout';
import type { PilotUser } from '../types';

interface Props {
    user: PilotUser;
    tickets_count: number;
    chats_count: number;
}

export default function Dashboard({ user, tickets_count, chats_count }: Props) {
    return (
        <AppLayout>
            <Head title="Dashboard — HelpDesk Pilot" />
            <h1 className="text-2xl font-bold">Halo, {user.name}</h1>
            <p className="mt-1 text-slate-500">Peran Anda: {user.role}. Ini halaman spike pilot Laravel for Rust.</p>

            <div className="mt-6 grid gap-4 sm:grid-cols-2">
                <Link
                    href="/tickets"
                    className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm hover:border-blue-400 dark:border-slate-800 dark:bg-slate-900"
                >
                    <p className="text-sm text-slate-500">Tiket yang terlihat oleh Anda</p>
                    <p className="mt-1 text-3xl font-bold">{tickets_count}</p>
                </Link>
                <Link
                    href="/chat"
                    className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm hover:border-blue-400 dark:border-slate-800 dark:bg-slate-900"
                >
                    <p className="text-sm text-slate-500">Percakapan chat</p>
                    <p className="mt-1 text-3xl font-bold">{chats_count}</p>
                </Link>
            </div>
        </AppLayout>
    );
}
