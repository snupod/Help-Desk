import { Link } from '@inertiajs/react';
import { LifeBuoy } from 'lucide-react';

import { Button } from '../components/ui/button';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <div className="flex min-h-screen flex-col items-center justify-center gap-6 bg-background px-6 text-center">
            <span className="flex size-12 items-center justify-center rounded-xl bg-primary text-primary-foreground">
                <LifeBuoy className="size-6" />
            </span>
            <div className="space-y-2">
                <p className="text-6xl font-semibold tracking-tight text-muted-foreground/40">{error.status}</p>
                <h1 className="text-xl font-semibold">{error.message}</h1>
                <p className="text-sm text-muted-foreground">
                    Halaman yang Anda cari tidak tersedia atau sudah dipindahkan.
                </p>
            </div>
            <Button asChild>
                <Link href="/">Kembali ke beranda</Link>
            </Button>
        </div>
    );
}
