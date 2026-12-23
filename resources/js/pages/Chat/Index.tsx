import { Head, Link, router } from '@inertiajs/react';
import { MessagesSquare, Plus } from 'lucide-react';

import { ConversationStatusBadge } from '../../components/badges';
import EmptyState from '../../components/empty-state';
import PageHeader from '../../components/page-header';
import { Button } from '../../components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '../../components/ui/card';
import AppLayout from '../../layouts/AppLayout';
import type { Conversation } from '../../types';
import { useListStream } from '../../use-list-stream';

interface Props {
    conversations: Conversation[];
}

const LIST_PROPS = ['conversations'];

function formatDate(value: string) {
    return new Date(value).toLocaleString('id-ID', {
        day: 'numeric',
        month: 'short',
        hour: '2-digit',
        minute: '2-digit',
    });
}

export default function Index({ conversations }: Props) {
    useListStream('/stream/conversations', LIST_PROPS);

    return (
        <AppLayout>
            <Head title="Chat — Help Desk" />

            <PageHeader
                title="Live chat"
                description="Percakapan pelanggan dengan chatbot dan agen."
                action={
                    <Button onClick={() => router.post('/chat')}>
                        <Plus />
                        Percakapan baru
                    </Button>
                }
            />

            {conversations.length === 0 ? (
                <EmptyState
                    icon={<MessagesSquare />}
                    title="Belum ada percakapan"
                    description="Klik “Percakapan baru” untuk memulai."
                    action={
                        <Button variant="outline" onClick={() => router.post('/chat')}>
                            Mulai percakapan
                        </Button>
                    }
                />
            ) : (
                <div className="grid gap-3 sm:grid-cols-2">
                    {conversations.map((conversation) => (
                        <Link key={conversation.id} href={`/chat/${conversation.id}`} className="group">
                            <Card className="h-full transition-colors group-hover:border-primary/50">
                                <CardHeader className="flex-row items-center justify-between gap-3">
                                    <CardTitle className="flex items-center gap-2">
                                        <span className="flex size-9 items-center justify-center rounded-lg bg-primary/10 text-primary">
                                            <MessagesSquare className="size-4" />
                                        </span>
                                        Percakapan #{conversation.id}
                                    </CardTitle>
                                    <ConversationStatusBadge status={conversation.status} />
                                </CardHeader>
                                <CardContent className="text-sm text-muted-foreground">
                                    Dibuat {formatDate(conversation.created_at)}
                                </CardContent>
                            </Card>
                        </Link>
                    ))}
                </div>
            )}
        </AppLayout>
    );
}
