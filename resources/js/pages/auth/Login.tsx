import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

export default function Login() {
    const form = useForm({ email: '', password: '', remember: false });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post('/login');
    }

    return (
        <>
            <Head title="Masuk — HelpDesk Pilot" />
            <div className="flex min-h-screen items-center justify-center bg-slate-50 px-4 text-slate-900 dark:bg-slate-950 dark:text-slate-100">
                <form
                    onSubmit={submit}
                    className="w-full max-w-sm rounded-2xl border border-slate-200 bg-white p-6 shadow-sm dark:border-slate-800 dark:bg-slate-900"
                >
                    <h1 className="text-xl font-bold">Masuk ke HelpDesk</h1>
                    <p className="mt-1 text-sm text-slate-500">Pilot Laravel for Rust — antarmuka contoh.</p>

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
                        autoComplete="current-password"
                    />
                    {form.errors.password && <p className="mt-1 text-sm text-red-600">{form.errors.password}</p>}

                    <label className="mt-4 flex items-center gap-2 text-sm">
                        <input
                            type="checkbox"
                            checked={form.data.remember}
                            onChange={(event) => form.setData('remember', event.target.checked)}
                        />
                        Ingat saya
                    </label>

                    <button
                        type="submit"
                        disabled={form.processing}
                        className="mt-5 w-full rounded-lg bg-blue-600 px-4 py-2 font-semibold text-white hover:bg-blue-700 disabled:opacity-60"
                    >
                        Masuk
                    </button>

                    <p className="mt-4 text-center text-sm text-slate-500">
                        Belum punya akun?{' '}
                        <Link href="/register" className="font-medium text-blue-600 hover:underline">
                            Daftar
                        </Link>
                    </p>
                </form>
            </div>
        </>
    );
}
