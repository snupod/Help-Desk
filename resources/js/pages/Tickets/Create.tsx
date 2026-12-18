import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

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
            <Head title="Tiket baru — HelpDesk Pilot" />
            <h1 className="text-2xl font-bold">Buat tiket baru</h1>

            <form onSubmit={submit} className="mt-6 max-w-xl space-y-4">
                <div>
                    <label className="block text-sm font-medium" htmlFor="subject">
                        Subjek
                    </label>
                    <input
                        id="subject"
                        type="text"
                        value={form.data.subject}
                        onChange={(event) => form.setData('subject', event.target.value)}
                        className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2 dark:border-slate-700 dark:bg-slate-800"
                    />
                    {form.errors.subject && <p className="mt-1 text-sm text-red-600">{form.errors.subject}</p>}
                </div>

                <div>
                    <label className="block text-sm font-medium" htmlFor="description">
                        Uraian masalah
                    </label>
                    <textarea
                        id="description"
                        rows={5}
                        value={form.data.description}
                        onChange={(event) => form.setData('description', event.target.value)}
                        className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2 dark:border-slate-700 dark:bg-slate-800"
                    />
                    {form.errors.description && <p className="mt-1 text-sm text-red-600">{form.errors.description}</p>}
                </div>

                <div className="grid gap-4 sm:grid-cols-2">
                    <div>
                        <label className="block text-sm font-medium" htmlFor="category">
                            Kategori
                        </label>
                        <select
                            id="category"
                            value={form.data.category}
                            onChange={(event) => form.setData('category', event.target.value)}
                            className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2 dark:border-slate-700 dark:bg-slate-800"
                        >
                            <option>Umum</option>
                            <option>Teknis</option>
                            <option>Penagihan</option>
                            <option>Layanan</option>
                        </select>
                        {form.errors.category && <p className="mt-1 text-sm text-red-600">{form.errors.category}</p>}
                    </div>
                    <div>
                        <label className="block text-sm font-medium" htmlFor="priority">
                            Prioritas
                        </label>
                        <select
                            id="priority"
                            value={form.data.priority}
                            onChange={(event) =>
                                form.setData('priority', event.target.value as 'low' | 'medium' | 'high')
                            }
                            className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2 dark:border-slate-700 dark:bg-slate-800"
                        >
                            <option value="low">Rendah</option>
                            <option value="medium">Sedang</option>
                            <option value="high">Tinggi</option>
                        </select>
                        {form.errors.priority && <p className="mt-1 text-sm text-red-600">{form.errors.priority}</p>}
                    </div>
                </div>

                <div className="flex items-center gap-3">
                    <button
                        type="submit"
                        disabled={form.processing}
                        className="rounded-lg bg-blue-600 px-4 py-2 text-sm font-semibold text-white hover:bg-blue-700 disabled:opacity-60"
                    >
                        Kirim tiket
                    </button>
                    <Link href="/tickets" className="text-sm text-slate-500 hover:text-blue-600">
                        Batal
                    </Link>
                </div>
            </form>
        </AppLayout>
    );
}
