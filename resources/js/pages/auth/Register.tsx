import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

export default function Register() {
    const form = useForm({ name: '', email: '', password: '', password_confirmation: '' });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post('/register');
    }

    return (
        <>
            <Head title="Daftar — HelpDesk Pilot" />
            <div className="flex min-h-screen items-center justify-center bg-slate-50 px-4 text-slate-900 dark:bg-slate-950 dark:text-slate-100">
                <form
                    onSubmit={submit}
                    className="w-full max-w-sm rounded-2xl border border-slate-200 bg-white p-6 shadow-sm dark:border-slate-800 dark:bg-slate-900"
                >
                    <h1 className="text-xl font-bold">Buat akun</h1>
                    <p className="mt-1 text-sm text-slate-500">Akun baru otomatis berperan sebagai pelanggan.</p>

                    <label className="mt-4 block text-sm font-medium" htmlFor="name">
                        Nama
                    </label>
                    <input
                        id="name"
                        type="text"
                        value={form.data.name}
                        onChange={(event) => form.setData('name', event.target.value)}
                        className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2 dark:border-slate-700 dark:bg-slate-800"
                        autoComplete="name"
                    />
                    {form.errors.name && <p className="mt-1 text-sm text-red-600">{form.errors.name}</p>}

                    <label className="mt-4 block text-sm font-medium" htmlFor="email">
                        Email
                    </label>
                    <input
                        id="email"
                        type="email"
                        value={form.data.email}
                        onChange={(event) => form.setData('email', event.target.value)}
                        className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2 dark:border-slate-700 dark:bg-slate-800"
                        autoComplete="email"
                    />
                    {form.errors.email && <p className="mt-1 text-sm text-red-600">{form.errors.email}</p>}

                    <label className="mt-4 block text-sm font-medium" htmlFor="password">
                        Kata sandi
                    </label>
                    <input
                        id="password"
                        type="password"
                        value={form.data.password}
                        onChange={(event) => form.setData('password', event.target.value)}
                        className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2 dark:border-slate-700 dark:bg-slate-800"
                        autoComplete="new-password"
                    />
                    {form.errors.password && <p className="mt-1 text-sm text-red-600">{form.errors.password}</p>}

                    <label className="mt-4 block text-sm font-medium" htmlFor="password_confirmation">
                        Konfirmasi kata sandi
                    </label>
                    <input
                        id="password_confirmation"
                        type="password"
                        value={form.data.password_confirmation}
                        onChange={(event) => form.setData('password_confirmation', event.target.value)}
                        className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2 dark:border-slate-700 dark:bg-slate-800"
                        autoComplete="new-password"
                    />

                    <button
                        type="submit"
                        disabled={form.processing}
                        className="mt-5 w-full rounded-lg bg-blue-600 px-4 py-2 font-semibold text-white hover:bg-blue-700 disabled:opacity-60"
                    >
                        Daftar dan masuk
                    </button>

                    <p className="mt-4 text-center text-sm text-slate-500">
                        Sudah punya akun?{' '}
                        <Link href="/login" className="font-medium text-blue-600 hover:underline">
                            Masuk
                        </Link>
                    </p>
                </form>
            </div>
        </>
    );
}
