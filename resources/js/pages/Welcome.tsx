import { Head, Link, usePage } from '@inertiajs/react';
import { ArrowRight, LifeBuoy, MessagesSquare, ShieldCheck, Ticket } from 'lucide-react';

import { Button } from '../components/ui/button';
import type { PilotUser } from '../types';

interface Props {
    laravelVersion: string;
}

const features = [
    {
        icon: Ticket,
        title: 'Tiket terstruktur',
        description: 'Catat, prioritaskan, dan pantau setiap permintaan sampai selesai.',
    },
    {
        icon: MessagesSquare,
        title: 'Live chat realtime',
        description: 'Percakapan pelanggan dan agen mengalir langsung tanpa muat ulang.',
    },
    {
        icon: ShieldCheck,
        title: 'Peran & akses',
        description: 'Pelanggan, agen, dan admin melihat hanya yang seharusnya mereka lihat.',
    },
];

export default function Welcome({ laravelVersion }: Props) {
    const page = usePage<{ user: PilotUser | null }>();
    const user = page.props.user;

    return (
        <>
            <Head title="Help Desk" />

            <div className="flex min-h-screen flex-col bg-background text-foreground">
                <header className="border-b">
                    <div className="mx-auto flex w-full max-w-6xl items-center justify-between px-4 py-3 sm:px-6">
                        <span className="flex items-center gap-2.5">
                            <span className="flex size-9 items-center justify-center rounded-lg bg-primary text-primary-foreground">
                                <LifeBuoy className="size-5" />
                            </span>
                            <span className="font-semibold tracking-tight">Help Desk</span>
                        </span>
                        <nav className="flex items-center gap-2">
                            {user ? (
                                <Button asChild>
                                    <Link href="/dashboard">Ke dashboard</Link>
                                </Button>
                            ) : (
                                <>
                                    <Button asChild variant="ghost">
                                        <Link href="/login">Masuk</Link>
                                    </Button>
                                    <Button asChild>
                                        <Link href="/register">Daftar</Link>
                                    </Button>
                                </>
                            )}
                        </nav>
                    </div>
                </header>

                <main className="flex-1">
                    <section className="mx-auto flex w-full max-w-6xl flex-col items-center px-4 py-20 text-center sm:px-6 lg:py-28">
                        <span className="mb-4 inline-flex items-center gap-1.5 rounded-full border bg-card px-3 py-1 text-xs font-medium text-muted-foreground">
                            <span className="size-1.5 rounded-full bg-success" />
                            Laravel for Rust
                        </span>
                        <h1 className="max-w-3xl text-4xl font-semibold tracking-tight text-balance sm:text-5xl lg:text-6xl">
                            Pusat bantuan yang cepat untuk tim dan pelanggan Anda
                        </h1>
                        <p className="mt-5 max-w-xl text-muted-foreground text-pretty sm:text-lg">
                            Kelola tiket, balas chat realtime, dan jaga setiap percakapan tetap dalam satu tempat.
                        </p>
                        <div className="mt-8 flex flex-wrap items-center justify-center gap-3">
                            <Button size="lg" asChild>
                                <Link href={user ? '/dashboard' : '/register'}>
                                    Mulai sekarang <ArrowRight />
                                </Link>
                            </Button>
                            <Button size="lg" variant="outline" asChild>
                                <Link href="/login">Sudah punya akun?</Link>
                            </Button>
                        </div>
                    </section>

                    <section className="mx-auto grid w-full max-w-6xl gap-4 px-4 pb-20 sm:px-6 md:grid-cols-3">
                        {features.map((feature) => (
                            <div key={feature.title} className="rounded-xl border bg-card p-6 shadow-sm">
                                <span className="flex size-10 items-center justify-center rounded-lg bg-primary/10 text-primary">
                                    <feature.icon className="size-5" />
                                </span>
                                <h2 className="mt-4 font-semibold">{feature.title}</h2>
                                <p className="mt-1 text-sm text-muted-foreground">{feature.description}</p>
                            </div>
                        ))}
                    </section>
                </main>

                <footer className="border-t">
                    <div className="mx-auto flex w-full max-w-6xl flex-wrap items-center justify-between gap-2 px-4 py-4 text-xs text-muted-foreground sm:px-6">
                        <span>Help Desk · dibangun dengan Laravel for Rust</span>
                        <span>v{laravelVersion}</span>
                    </div>
                </footer>
            </div>
        </>
    );
}
