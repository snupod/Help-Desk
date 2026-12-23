import { Bell, BellOff } from 'lucide-react';
import { useState } from 'react';

import { notificationPermission, requestNotificationPermission } from '../realtime';
import { Button } from './ui/button';

export default function NotificationToggle() {
    const [permission, setPermission] = useState(notificationPermission());

    if (permission === 'unsupported') {
        return null;
    }

    const enabled = permission === 'granted';

    return (
        <Button
            variant="ghost"
            size="icon"
            aria-label={enabled ? 'Notifikasi browser aktif' : 'Aktifkan notifikasi browser'}
            title={enabled ? 'Notifikasi browser aktif' : 'Aktifkan notifikasi browser'}
            onClick={async () => {
                await requestNotificationPermission();
                setPermission(notificationPermission());
            }}
        >
            {enabled ? <Bell /> : <BellOff />}
        </Button>
    );
}
