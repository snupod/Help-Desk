import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Button } from '../../components/ui/button';
import { Input } from '../../components/ui/input';
import { Label } from '../../components/ui/label';
import AuthLayout from '../../layouts/AuthLayout';

export default function Login() {
    const form = useForm({ email: '', password: '', remember: false });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post('/login');
    }

    return (
        <AuthLayout
            title="Masuk — Help Desk"
            heading="Masuk ke akun Anda"
            description="Kelola tiket dan percakapan pelanggan dari satu tempat."
            footer={
                <>
                    Belum punya akun?{' '}
                    <Link href="/register" className="font-medium text-primary hover:underline">
                        Daftar
                    </Link>
                </>
            }
        >
            <form onSubmit={submit} className="space-y-4">
                <div className="space-y-2">
                    <Label htmlFor="email">Email</Label>
                    <Input
                        id="email"
                        type="email"
                        value={form.data.email}
                        onChange={(event) => form.setData('email', event.target.value)}
                        autoComplete="email"
                        aria-invalid={Boolean(form.errors.email)}
                        placeholder="nama@perusahaan.com"
                    />
                    {form.errors.email && <p className="text-sm text-destructive">{form.errors.email}</p>}
                </div>

                <div className="space-y-2">
                    <Label htmlFor="password">Kata sandi</Label>
                    <Input
                        id="password"
                        type="password"
                        value={form.data.password}
                        onChange={(event) => form.setData('password', event.target.value)}
                        autoComplete="current-password"
                        aria-invalid={Boolean(form.errors.password)}
                    />
                    {form.errors.password && <p className="text-sm text-destructive">{form.errors.password}</p>}
                </div>

                <label className="flex items-center gap-2 text-sm text-muted-foreground">
                    <input
                        type="checkbox"
                        checked={form.data.remember}
                        onChange={(event) => form.setData('remember', event.target.checked)}
                        className="size-4 rounded border-input accent-primary"
                    />
                    Ingat saya
                </label>

                <Button type="submit" className="w-full" disabled={form.processing}>
                    {form.processing ? 'Memproses…' : 'Masuk'}
                </Button>
            </form>
        </AuthLayout>
    );
}
