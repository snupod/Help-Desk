import { Head, Link, router } from '@inertiajs/react';

import AppLayout from '../../layouts/AppLayout';
import { conversationStatusLabel, type Conversation } from '../../types';

interface Props {
    conversations: Conversation[];
}

export default function Index({ conversations }: Props) {
    return (
        <AppLayout>
            <Head title="Chat — HelpDesk Pilot" />
            <div className="flex items-center justify-between">
                <h1 className="text-2xl font-bold">Live chat</h1>
                <button
                    type="button"
                    onClick={() => router.post('/chat')}
                    className="rounded-lg bg-blue-600 px-4 py-2 text-sm font-semibold text-white hover:bg-blue-700"
                >
                    Percakapan baru
                </button>
            </div>

            {conversations.length === 0 ? (
                <p className="mt-6 text-slate-500">Belum ada percakapan. Klik “Percakapan baru” untuk mulai.</p>
            ) : (
                <ul className="mt-6 space-y-3">
                    {conversations.map((conversation) => (
                        <li key={conversation.id}>
                            <Link
                                href={`/chat/${conversation.id}`}
                                className="block rounded-xl border border-slate-200 bg-white p-4 shadow-sm hover:border-blue-400 dark:border-slate-800 dark:bg-slate-900"
                            >
                                <span className="font-semibold">Percakapan #{conversation.id}</span>
                                <span className="mt-1 block text-sm text-slate-500">
                                    Status: {conversationStatusLabel[conversation.status]}
                                </span>
                            </Link>
                        </li>
                    ))}
                </ul>
            )}
        </AppLayout>
    );
}
