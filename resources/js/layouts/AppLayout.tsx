import { Link, router, usePage } from '@inertiajs/react';
import type { PropsWithChildren } from 'react';

import type { PilotUser } from '../types';

export default function AppLayout({ children }: PropsWithChildren) {
    const page = usePage<{ user: PilotUser | null }>();
    const user = page.props.user;

    return (
        <div className="min-h-screen bg-slate-50 text-slate-900 dark:bg-slate-950 dark:text-slate-100">
            <header className="border-b border-slate-200 bg-white dark:border-slate-800 dark:bg-slate-900">
                <div className="mx-auto flex max-w-5xl items-center justify-between px-4 py-3">
                    <Link href="/dashboard" className="font-bold text-blue-700 dark:text-blue-300">
                        🛟 HelpDesk Pilot
                    </Link>
                    <nav className="flex items-center gap-4 text-sm">
                        <Link href="/dashboard" className="hover:text-blue-600">
                            Dashboard
                        </Link>
                        <Link href="/tickets" className="hover:text-blue-600">
                            Tiket
                        </Link>
                        <Link href="/chat" className="hover:text-blue-600">
                            Chat
                        </Link>
                        {user && (
                            <>
                                <span className="text-slate-500">
                                    {user.name} ({user.role})
                                </span>
                                <button
                                    type="button"
                                    onClick={() => router.post('/logout')}
                                    className="rounded-lg bg-slate-100 px-3 py-1.5 font-medium hover:bg-slate-200 dark:bg-slate-800 dark:hover:bg-slate-700"
                                >
                                    Keluar
                                </button>
                            </>
                        )}
                    </nav>
                </div>
            </header>
            <main className="mx-auto max-w-5xl px-4 py-8">{children}</main>
        </div>
    );
}
