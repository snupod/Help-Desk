import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Button } from '../../components/ui/button';
import { Input } from '../../components/ui/input';
import { Label } from '../../components/ui/label';
import AuthLayout from '../../layouts/AuthLayout';

export default function Register() {
    const form = useForm({ name: '', email: '', password: '', password_confirmation: '' });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post('/register');
    }

    return (
        <AuthLayout
            title="Daftar — Help Desk"
            heading="Buat akun baru"
            description="Akun baru otomatis berperan sebagai pelanggan."
            footer={
                <>
                    Sudah punya akun?{' '}
                    <Link href="/login" className="font-medium text-primary hover:underline">
                        Masuk
                    </Link>
                </>
            }
        >
            <form onSubmit={submit} className="space-y-4">
                <div className="space-y-2">
                    <Label htmlFor="name">Nama</Label>
                    <Input
                        id="name"
                        type="text"
                        value={form.data.name}
                        onChange={(event) => form.setData('name', event.target.value)}
                        autoComplete="name"
                        aria-invalid={Boolean(form.errors.name)}
                    />
                    {form.errors.name && <p className="text-sm text-destructive">{form.errors.name}</p>}
                </div>

                <div className="space-y-2">
                    <Label htmlFor="email">Email</Label>
                    <Input
                        id="email"
                        type="email"
                        value={form.data.email}
                        onChange={(event) => form.setData('email', event.target.value)}
                        autoComplete="email"
                        aria-invalid={Boolean(form.errors.email)}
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
                        autoComplete="new-password"
                        aria-invalid={Boolean(form.errors.password)}
                    />
                    {form.errors.password && <p className="text-sm text-destructive">{form.errors.password}</p>}
                </div>

                <div className="space-y-2">
                    <Label htmlFor="password_confirmation">Konfirmasi kata sandi</Label>
                    <Input
                        id="password_confirmation"
                        type="password"
                        value={form.data.password_confirmation}
                        onChange={(event) => form.setData('password_confirmation', event.target.value)}
                        autoComplete="new-password"
                    />
                </div>

                <Button type="submit" className="w-full" disabled={form.processing}>
                    {form.processing ? 'Memproses…' : 'Daftar dan masuk'}
                </Button>
            </form>
        </AuthLayout>
    );
}
