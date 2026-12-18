import { Head, router, useForm, usePage } from '@inertiajs/react';
import { useEffect, useMemo, useState, useCallback } from 'react';
import type { FormEvent } from 'react';

import AppLayout from '../../layouts/AppLayout';
import { conversationStatusLabel, type Conversation, type Message, type PilotUser } from '../../types';

interface Props {
    conversation: Conversation;
    messages: Message[];
}

export default function Show({ conversation, messages }: Props) {
    const page = usePage<{ user: PilotUser | null }>();
    const user = page.props.user;
    const isStaff = user?.role === 'agent' || user?.role === 'admin';

    const [liveMessages, setLiveMessages] = useState<Message[]>([]);
    const [streamState, setStreamState] = useState('menghubungkan');

    const form = useForm({ content: '' });

    const allMessages = useMemo(() => {
        const byId = new Map<number, Message>();
        for (const message of messages) byId.set(message.id, message);
        for (const message of liveMessages) byId.set(message.id, message);
        return [...byId.values()].sort((a, b) => a.id - b.id);
    }, [messages, liveMessages]);

    const appendLive = useCallback((message: Message) => {
        setLiveMessages((current) =>
            current.some((existing) => existing.id === message.id) ? current : [...current, message],
        );
    }, []);

    useEffect(() => {
        const source = new EventSource(`/chat/${conversation.id}/stream`);

        source.addEventListener('ready', () => setStreamState('terhubung'));
        source.addEventListener('message', (event) => {
            try {
                appendLive(JSON.parse(event.data) as Message);
            } catch {
                // Abaikan frame SSE yang bukan JSON pesan.
            }
        });
        source.onerror = () => setStreamState('terputus, mencoba lagi');

        return () => source.close();
    }, [conversation.id, appendLive]);

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post(`/chat/${conversation.id}/messages`, {
            preserveScroll: true,
            onSuccess: () => form.reset('content'),
        });
    }

    return (
        <AppLayout>
            <Head title={`Chat #${conversation.id} — HelpDesk Pilot`} />
            <div className="flex flex-wrap items-center justify-between gap-3">
                <div>
                    <h1 className="text-2xl font-bold">Percakapan #{conversation.id}</h1>
                    <p className="mt-1 text-sm text-slate-500">
                        Status: {conversationStatusLabel[conversation.status]} · SSE: {streamState}
                    </p>
                </div>
                <div className="flex gap-2">
                    {user?.id === conversation.customer_id && conversation.status === 'bot' && (
                        <button
                            type="button"
                            onClick={() =>
                                router.post(`/chat/${conversation.id}/escalate`, {}, { preserveScroll: true })
                            }
                            className="rounded-lg bg-amber-500 px-4 py-2 text-sm font-semibold text-white hover:bg-amber-600"
                        >
                            Bicara dengan agen
                        </button>
                    )}
                    {isStaff && conversation.status !== 'active' && (
                        <button
                            type="button"
                            onClick={() => router.post(`/chat/${conversation.id}/claim`, {}, { preserveScroll: true })}
                            className="rounded-lg bg-emerald-600 px-4 py-2 text-sm font-semibold text-white hover:bg-emerald-700"
                        >
                            Klaim sebagai agen
                        </button>
                    )}
                </div>
            </div>

            <div className="mt-6 space-y-3 rounded-2xl border border-slate-200 bg-white p-4 shadow-sm dark:border-slate-800 dark:bg-slate-900">
                {allMessages.length === 0 ? (
                    <p className="text-slate-500">Belum ada pesan. Tulis pertanyaan pertama Anda.</p>
                ) : (
                    allMessages.map((message) => {
                        const mine = message.sender_type === 'customer';
                        return (
                            <div key={message.id} className={mine ? 'flex justify-end' : 'flex justify-start'}>
                                <div
                                    className={
                                        mine
                                            ? 'max-w-[75%] rounded-2xl rounded-br-sm bg-blue-600 px-4 py-2 text-white'
                                            : 'max-w-[75%] rounded-2xl rounded-bl-sm bg-slate-100 px-4 py-2 dark:bg-slate-800'
                                    }
                                >
                                    <p className="text-xs font-semibold opacity-80">
                                        {message.sender_name ?? message.sender_type}
                                    </p>
                                    <p className="whitespace-pre-wrap">{message.content}</p>
                                </div>
                            </div>
                        );
                    })
                )}
            </div>

            <form onSubmit={submit} className="mt-4 flex gap-2">
                <input
                    type="text"
                    value={form.data.content}
                    onChange={(event) => form.setData('content', event.target.value)}
                    placeholder="Tulis pesan…"
                    className="flex-1 rounded-lg border border-slate-300 px-3 py-2 dark:border-slate-700 dark:bg-slate-800"
                />
                {form.errors.content && <p className="text-sm text-red-600">{form.errors.content}</p>}
                <button
                    type="submit"
                    disabled={form.processing || !form.data.content.trim()}
                    className="rounded-lg bg-blue-600 px-4 py-2 text-sm font-semibold text-white hover:bg-blue-700 disabled:opacity-60"
                >
                    Kirim
                </button>
            </form>
        </AppLayout>
    );
}
