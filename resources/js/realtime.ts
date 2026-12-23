import { configureEcho } from '@laravel/echo-react';

export const realtimeEnabled = Boolean(import.meta.env.VITE_REVERB_APP_KEY);

if (realtimeEnabled) {
    configureEcho({ broadcaster: 'reverb', namespace: false });
}

export function notificationsSupported() {
    return typeof window !== 'undefined' && 'Notification' in window;
}

export function notificationPermission(): NotificationPermission | 'unsupported' {
    return notificationsSupported() ? Notification.permission : 'unsupported';
}

export async function requestNotificationPermission() {
    if (notificationsSupported()) {
        await Notification.requestPermission();
    }
}

export function showNotification(title: string, body: string) {
    if (notificationsSupported() && Notification.permission === 'granted') {
        new Notification(title, { body });
    }
}
