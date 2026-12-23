import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import PageHeader from '../../components/page-header';
import { Button } from '../../components/ui/button';
import { Card, CardContent, CardFooter } from '../../components/ui/card';
import { Input } from '../../components/ui/input';
import { Label } from '../../components/ui/label';
import { Select } from '../../components/ui/select';
import { Textarea } from '../../components/ui/textarea';
import AppLayout from '../../layouts/AppLayout';

export default function Create() {
    const form = useForm({
        subject: '',
        description: '',
        category: 'Umum',
        priority: 'medium' as 'low' | 'medium' | 'high',
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post('/tickets');
    }

    return (
        <AppLayout>
            <Head title="Tiket baru — Help Desk" />

            <PageHeader title="Buat tiket baru" description="Jelaskan masalah Anda agar tim kami bisa membantu." />

            <form onSubmit={submit}>
                <Card className="max-w-2xl">
                    <CardContent className="space-y-5">
                        <div className="space-y-2">
                            <Label htmlFor="subject">Subjek</Label>
                            <Input
                                id="subject"
                                type="text"
                                value={form.data.subject}
                                onChange={(event) => form.setData('subject', event.target.value)}
                                aria-invalid={Boolean(form.errors.subject)}
                                placeholder="Ringkasan singkat masalah"
                            />
                            {form.errors.subject && <p className="text-sm text-destructive">{form.errors.subject}</p>}
                        </div>

                        <div className="space-y-2">
                            <Label htmlFor="description">Uraian masalah</Label>
                            <Textarea
                                id="description"
                                rows={6}
                                value={form.data.description}
                                onChange={(event) => form.setData('description', event.target.value)}
                                aria-invalid={Boolean(form.errors.description)}
                                placeholder="Apa yang terjadi, kapan, dan langkah apa yang sudah dicoba?"
                            />
                            {form.errors.description && (
                                <p className="text-sm text-destructive">{form.errors.description}</p>
                            )}
                        </div>

                        <div className="grid gap-5 sm:grid-cols-2">
                            <div className="space-y-2">
                                <Label htmlFor="category">Kategori</Label>
                                <Select
                                    id="category"
                                    value={form.data.category}
                                    onChange={(event) => form.setData('category', event.target.value)}
                                    aria-invalid={Boolean(form.errors.category)}
                                >
                                    <option>Umum</option>
                                    <option>Teknis</option>
                                    <option>Penagihan</option>
                                    <option>Layanan</option>
                                </Select>
                                {form.errors.category && (
                                    <p className="text-sm text-destructive">{form.errors.category}</p>
                                )}
                            </div>

                            <div className="space-y-2">
                                <Label htmlFor="priority">Prioritas</Label>
                                <Select
                                    id="priority"
                                    value={form.data.priority}
                                    onChange={(event) =>
                                        form.setData('priority', event.target.value as 'low' | 'medium' | 'high')
                                    }
                                    aria-invalid={Boolean(form.errors.priority)}
                                >
                                    <option value="low">Rendah</option>
                                    <option value="medium">Sedang</option>
                                    <option value="high">Tinggi</option>
                                </Select>
                                {form.errors.priority && (
                                    <p className="text-sm text-destructive">{form.errors.priority}</p>
                                )}
                            </div>
                        </div>
                    </CardContent>

                    <CardFooter className="justify-between">
                        <Button asChild variant="ghost">
                            <Link href="/tickets">Batal</Link>
                        </Button>
                        <Button type="submit" disabled={form.processing}>
                            {form.processing ? 'Mengirim…' : 'Kirim tiket'}
                        </Button>
                    </CardFooter>
                </Card>
            </form>
        </AppLayout>
    );
}
