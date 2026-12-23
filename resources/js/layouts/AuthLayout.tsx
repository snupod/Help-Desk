import { Head, Link } from '@inertiajs/react';
import { LifeBuoy } from 'lucide-react';
import type { PropsWithChildren, ReactNode } from 'react';

interface AuthLayoutProps {
    title: string;
    heading: string;
    description?: string;
    footer?: ReactNode;
}

export default function AuthLayout({
    title,
    heading,
    description,
    footer,
    children,
}: PropsWithChildren<AuthLayoutProps>) {
    return (
        <>
            <Head title={title} />
            <div className="relative flex min-h-screen flex-col items-center justify-center overflow-hidden bg-background px-4 py-12">
                <div className="pointer-events-none absolute -top-32 -left-32 size-96 rounded-full bg-primary/10 blur-3xl" />
                <div className="pointer-events-none absolute -right-32 -bottom-32 size-96 rounded-full bg-primary/10 blur-3xl" />

                <Link href="/" className="relative mb-8 flex items-center gap-2.5">
                    <span className="flex size-10 items-center justify-center rounded-xl bg-primary text-primary-foreground">
                        <LifeBuoy className="size-5" />
                    </span>
                    <span className="text-lg font-semibold tracking-tight">Help Desk</span>
                </Link>

                <div className="relative w-full max-w-sm rounded-xl border bg-card p-6 shadow-sm sm:p-8">
                    <div className="mb-6 space-y-1.5">
                        <h1 className="text-xl font-semibold tracking-tight">{heading}</h1>
                        {description && <p className="text-sm text-muted-foreground">{description}</p>}
                    </div>
                    {children}
                </div>

                {footer && <div className="relative mt-6 text-sm text-muted-foreground">{footer}</div>}
            </div>
        </>
    );
}
