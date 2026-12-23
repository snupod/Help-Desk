import { router } from '@inertiajs/react';
import { useEffect } from 'react';

/**
 * Muat ulang prop tertentu saat server mengirim event `changed` lewat SSE.
 * `only` harus berupa referensi stabil (konstanta di luar komponen).
 */
export function useListStream(url: string, only: string[]) {
    useEffect(() => {
        const source = new EventSource(url);
        let ready = false;

        source.addEventListener('ready', () => {
            ready = true;
        });
        source.addEventListener('changed', () => {
            if (ready) {
                router.reload({ only });
            }
        });

        return () => source.close();
    }, [url, only]);
}
