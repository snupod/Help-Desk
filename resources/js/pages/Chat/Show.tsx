import { Head, router, useForm, usePage } from '@inertiajs/react';
import { Bot, Headset, LifeBuoy, Send, ShieldCheck } from 'lucide-react';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import type { FormEvent } from 'react';

import { ConversationStatusBadge } from '../../components/badges';
import { Button } from '../../components/ui/button';
import { Card } from '../../components/ui/card';
import { Input } from '../../components/ui/input';
import AppLayout from '../../layouts/AppLayout';
import { cn } from '../../lib/utils';
import type { Conversation, Message, PilotUser } from '../../types';

interface Props {
    conversation: Conversation;
    messages: Message[];
}

const senderLabel: Record<Message['sender_type'], string> = {
    customer: 'Pelanggan',
    agent: 'Agen',
    bot: 'Chatbot',
    system: 'Sistem',
};

export default function Show({ conversation, messages }: Props) {
    const page = usePage<{ user: PilotUser | null }>();
    const user = page.props.user;
    const isStaff = user?.role === 'agent' || user?.role === 'admin';

    const [liveMessages, setLiveMessages] = useState<Message[]>([]);
    const [streamState, setStreamState] = useState('menghubungkan');
    const bottomRef = useRef<HTMLDivElement>(null);

    const form = useForm({ content: '' });

    const allMessages = useMemo(() => {
        const byId = new Map<number, Message>();
        for (const message of messages) byId.set(message.id, message);
        for (const message of liveMessages) {
            if (message.conversation_id === conversation.id) {
                byId.set(message.id, message);
            }
        }
        return [...byId.values()].sort((a, b) => a.id - b.id);
    }, [messages, liveMessages, conversation.id]);

    const appendLive = useCallback((message: Message) => {
        setLiveMessages((current) =>
            current.some((existing) => existing.id === message.id) ? current : [...current, message],
        );
    }, []);

    useEffect(() => {
        setLiveMessages([]);
        setStreamState('menghubungkan');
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

    useEffect(() => {
        bottomRef.current?.scrollIntoView({ block: 'end' });
    }, [allMessages.length]);

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post(`/chat/${conversation.id}/messages`, {
            preserveScroll: true,
            onSuccess: () => form.reset('content'),
        });
    }

    const connected = streamState === 'terhubung';

    return (
        <AppLayout>
            <Head title={`Chat #${conversation.id} — Help Desk`} />

            <div className="mb-6 flex flex-wrap items-center justify-between gap-3">
                <div className="space-y-1">
                    <div className="flex flex-wrap items-center gap-2">
                        <h1 className="text-2xl font-semibold tracking-tight">Percakapan #{conversation.id}</h1>
                        <ConversationStatusBadge status={conversation.status} />
                        <span className="inline-flex items-center gap-1.5 text-xs text-muted-foreground">
                            <span
                                className={cn(
                                    'size-2 rounded-full',
                                    connected ? 'bg-success' : 'animate-pulse bg-warning',
                                )}
                            />
                            SSE {streamState}
                        </span>
                    </div>
                </div>
                <div className="flex gap-2">
                    {user?.id === conversation.customer_id && conversation.status === 'bot' && (
                        <Button
                            variant="secondary"
                            onClick={() =>
                                router.post(`/chat/${conversation.id}/escalate`, {}, { preserveScroll: true })
                            }
                        >
                            <Headset />
                            Bicara dengan agen
                        </Button>
                    )}
                    {isStaff && conversation.status !== 'active' && conversation.status !== 'closed' && (
                        <Button
                            onClick={() => router.post(`/chat/${conversation.id}/claim`, {}, { preserveScroll: true })}
                        >
                            <ShieldCheck />
                            Klaim sebagai agen
                        </Button>
                    )}
                </div>
            </div>

            <Card className="flex h-[60vh] flex-col gap-0 overflow-hidden py-0">
                <div className="flex-1 space-y-4 overflow-y-auto p-4">
                    {allMessages.length === 0 ? (
                        <div className="flex h-full flex-col items-center justify-center gap-2 text-center text-muted-foreground">
                            <LifeBuoy className="size-8" />
                            <p>Belum ada pesan. Tulis pertanyaan pertama Anda.</p>
                        </div>
                    ) : (
                        allMessages.map((message) => <Bubble key={message.id} message={message} />)
                    )}
                    <div ref={bottomRef} />
                </div>

                <form onSubmit={submit} className="flex items-center gap-2 border-t bg-card p-3">
                    <Input
                        type="text"
                        value={form.data.content}
                        onChange={(event) => form.setData('content', event.target.value)}
                        placeholder="Tulis pesan…"
                        aria-invalid={Boolean(form.errors.content)}
                        className="flex-1"
                    />
                    <Button type="submit" size="icon" disabled={form.processing || !form.data.content.trim()}>
                        <Send />
                    </Button>
                </form>
                {form.errors.content && <p className="px-3 pb-2 text-sm text-destructive">{form.errors.content}</p>}
            </Card>
        </AppLayout>
    );
}

function Bubble({ message }: { message: Message }) {
    if (message.sender_type === 'system') {
        return <p className="text-center text-xs text-muted-foreground">{message.content}</p>;
    }

    const mine = message.sender_type === 'customer';

    return (
        <div className={cn('flex gap-2', mine ? 'justify-end' : 'justify-start')}>
            {!mine && (
                <span className="mt-1 flex size-7 shrink-0 items-center justify-center rounded-full bg-muted text-muted-foreground">
                    {message.sender_type === 'bot' ? <Bot className="size-4" /> : <Headset className="size-4" />}
                </span>
            )}
            <div
                className={cn(
                    'max-w-[75%] rounded-2xl px-4 py-2 text-sm',
                    mine
                        ? 'rounded-br-sm bg-primary text-primary-foreground'
                        : 'rounded-bl-sm bg-muted text-foreground',
                )}
            >
                <p className="text-xs font-semibold opacity-70">
                    {message.sender_name ?? senderLabel[message.sender_type]}
                </p>
                <p className="whitespace-pre-wrap">{message.content}</p>
            </div>
        </div>
    );
}
