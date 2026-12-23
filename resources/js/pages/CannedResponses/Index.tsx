import { Head, router, useForm } from '@inertiajs/react';
import { FileText, Trash2 } from 'lucide-react';
import type { FormEvent } from 'react';

import EmptyState from '../../components/empty-state';
import PageHeader from '../../components/page-header';
import { Button } from '../../components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '../../components/ui/card';
import { Input } from '../../components/ui/input';
import { Label } from '../../components/ui/label';
import { Textarea } from '../../components/ui/textarea';
import AppLayout from '../../layouts/AppLayout';
import type { CannedResponse } from '../../types';

interface Props {
    responses: CannedResponse[];
}

export default function Index({ responses }: Props) {
    const form = useForm({ title: '', body: '' });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post('/canned-responses', {
            preserveScroll: true,
            onSuccess: () => form.reset(),
        });
    }

    return (
        <AppLayout>
            <Head title="Template balasan — Help Desk" />

            <PageHeader
                title="Template balasan"
                description="Balasan siap pakai yang bisa dipilih agen saat membalas tiket."
            />

            <div className="grid gap-6 lg:grid-cols-3">
                <Card>
                    <CardHeader>
                        <CardTitle>Template baru</CardTitle>
                    </CardHeader>
                    <form onSubmit={submit}>
                        <CardContent className="space-y-4">
                            <div className="space-y-2">
                                <Label htmlFor="title">Judul</Label>
                                <Input
                                    id="title"
                                    value={form.data.title}
                                    onChange={(event) => form.setData('title', event.target.value)}
                                    aria-invalid={Boolean(form.errors.title)}
                                    placeholder="Salam pembuka"
                                />
                                {form.errors.title && <p className="text-sm text-destructive">{form.errors.title}</p>}
                            </div>
                            <div className="space-y-2">
                                <Label htmlFor="body">Isi balasan</Label>
                                <Textarea
                                    id="body"
                                    rows={5}
                                    value={form.data.body}
                                    onChange={(event) => form.setData('body', event.target.value)}
                                    aria-invalid={Boolean(form.errors.body)}
                                    placeholder="Halo, terima kasih sudah menghubungi kami…"
                                />
                                {form.errors.body && <p className="text-sm text-destructive">{form.errors.body}</p>}
                            </div>
                            <Button type="submit" disabled={form.processing}>
                                {form.processing ? 'Menyimpan…' : 'Simpan template'}
                            </Button>
                        </CardContent>
                    </form>
                </Card>

                <div className="space-y-3 lg:col-span-2">
                    {responses.length === 0 ? (
                        <EmptyState
                            icon={<FileText />}
                            title="Belum ada template"
                            description="Template yang Anda simpan akan muncul di sini dan di form balasan tiket."
                        />
                    ) : (
                        responses.map((response) => (
                            <Card key={response.id} className="gap-3">
                                <CardHeader className="flex-row items-start justify-between gap-3">
                                    <CardTitle>{response.title}</CardTitle>
                                    <Button
                                        variant="ghost"
                                        size="icon"
                                        aria-label={`Hapus template ${response.title}`}
                                        onClick={() =>
                                            router.delete(`/canned-responses/${response.id}`, { preserveScroll: true })
                                        }
                                    >
                                        <Trash2 className="text-muted-foreground" />
                                    </Button>
                                </CardHeader>
                                <CardContent>
                                    <p className="text-sm whitespace-pre-wrap text-muted-foreground">{response.body}</p>
                                </CardContent>
                            </Card>
                        ))
                    )}
                </div>
            </div>
        </AppLayout>
    );
}
