import { Link, router, usePage } from '@inertiajs/react';
import {
    BarChart3,
    LayoutDashboard,
    LifeBuoy,
    LogOut,
    Menu,
    MessagesSquare,
    Plug,
    Ticket,
    FileText,
} from 'lucide-react';
import type { PropsWithChildren } from 'react';
import { useState } from 'react';

import NotificationToggle from '../components/notification-toggle';
import RealtimeNotifications from '../components/realtime-notifications';
import { Avatar, AvatarFallback } from '../components/ui/avatar';
import { Button } from '../components/ui/button';
import { Dialog, DialogContent, DialogTitle } from '../components/ui/dialog';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '../components/ui/dropdown-menu';
import { cn } from '../lib/utils';
import { realtimeEnabled } from '../realtime';
import type { PilotUser } from '../types';

const baseNavigation = [
    { href: '/dashboard', label: 'Dashboard', icon: LayoutDashboard },
    { href: '/tickets', label: 'Tiket', icon: Ticket },
    { href: '/chat', label: 'Chat', icon: MessagesSquare },
];

const staffNavigation = [
    { href: '/integrations', label: 'Integrasi', icon: Plug },
    { href: '/canned-responses', label: 'Template', icon: FileText },
    { href: '/reports', label: 'Laporan', icon: BarChart3 },
];

type NavigationItem = (typeof baseNavigation)[number];

function initials(name: string) {
    return name
        .split(' ')
        .filter(Boolean)
        .slice(0, 2)
        .map((part) => part[0]?.toUpperCase())
        .join('');
}

export default function AppLayout({ children }: PropsWithChildren) {
    const page = usePage<{ user: PilotUser | null }>();
    const user = page.props.user;
    const url = page.url;
    const [menuOpen, setMenuOpen] = useState(false);

    const isStaff = user?.role === 'agent' || user?.role === 'admin';
    const navigation = isStaff ? [...baseNavigation, ...staffNavigation] : baseNavigation;

    const isActive = (href: string) => url === href || url.startsWith(`${href}/`);

    return (
        <div className="min-h-screen bg-background text-foreground md:flex">
            {realtimeEnabled && user && <RealtimeNotifications user={user} />}

            <aside className="sticky top-0 hidden h-screen w-64 shrink-0 flex-col border-r bg-card md:flex">
                <Brand />
                <SidebarNav navigation={navigation} isActive={isActive} />
                {user && <SidebarUser user={user} />}
            </aside>

            <div className="flex min-w-0 flex-1 flex-col">
                <header className="sticky top-0 z-30 flex items-center justify-between border-b bg-background/95 px-4 py-3 backdrop-blur md:hidden">
                    <div className="flex items-center gap-2">
                        <Button variant="ghost" size="icon" aria-label="Buka menu" onClick={() => setMenuOpen(true)}>
                            <Menu />
                        </Button>
                        <Link href="/dashboard" className="flex items-center gap-2 font-semibold">
                            <span className="flex size-8 items-center justify-center rounded-lg bg-primary text-primary-foreground">
                                <LifeBuoy className="size-4" />
                            </span>
                            Help Desk
                        </Link>
                    </div>
                    {user && (
                        <div className="flex items-center gap-1">
                            <NotificationToggle />
                            <Button
                                variant="ghost"
                                size="icon"
                                aria-label="Keluar"
                                onClick={() => router.post('/logout')}
                            >
                                <LogOut />
                            </Button>
                        </div>
                    )}
                </header>

                <main className="mx-auto w-full max-w-6xl flex-1 px-4 py-6 sm:px-6 md:px-8 md:py-10">{children}</main>
            </div>

            <Dialog open={menuOpen} onOpenChange={setMenuOpen}>
                <DialogContent
                    showCloseButton={false}
                    className="fixed inset-y-0 left-0 top-0 flex h-full w-72 max-w-[85vw] translate-x-0 translate-y-0 flex-col gap-0 rounded-none border-r p-0 sm:max-w-xs"
                >
                    <DialogTitle className="sr-only">Menu navigasi</DialogTitle>
                    <Brand />
                    <div onClick={() => setMenuOpen(false)} className="flex-1">
                        <SidebarNav navigation={navigation} isActive={isActive} />
                    </div>
                    {user && <SidebarUser user={user} />}
                </DialogContent>
            </Dialog>
        </div>
    );
}

function Brand() {
    return (
        <Link href="/dashboard" className="flex items-center gap-2.5 px-6 py-5">
            <span className="flex size-9 items-center justify-center rounded-lg bg-primary text-primary-foreground">
                <LifeBuoy className="size-5" />
            </span>
            <span>
                <span className="block text-sm leading-tight font-semibold">Help Desk</span>
                <span className="block text-xs text-muted-foreground">Pusat bantuan</span>
            </span>
        </Link>
    );
}

function SidebarNav({ navigation, isActive }: { navigation: NavigationItem[]; isActive: (href: string) => boolean }) {
    return (
        <nav className="flex-1 space-y-1 px-3 py-2">
            {navigation.map((item) => (
                <Link
                    key={item.href}
                    href={item.href}
                    className={cn(
                        'flex items-center gap-3 rounded-md px-3 py-2 text-sm font-medium transition-colors',
                        isActive(item.href)
                            ? 'bg-accent text-accent-foreground'
                            : 'text-muted-foreground hover:bg-accent/60 hover:text-foreground',
                    )}
                >
                    <item.icon className="size-4" />
                    {item.label}
                </Link>
            ))}
        </nav>
    );
}

function SidebarUser({ user }: { user: PilotUser }) {
    return (
        <div className="border-t p-3">
            <div className="mb-1 flex items-center justify-between px-1">
                <span className="text-xs font-medium text-muted-foreground">Realtime</span>
                <NotificationToggle />
            </div>
            <DropdownMenu>
                <DropdownMenuTrigger asChild>
                    <button
                        type="button"
                        className="flex w-full items-center gap-3 rounded-md px-2 py-2 text-left transition-colors hover:bg-accent"
                    >
                        <Avatar>
                            <AvatarFallback>{initials(user.name)}</AvatarFallback>
                        </Avatar>
                        <span className="min-w-0 flex-1">
                            <span className="block truncate text-sm font-medium">{user.name}</span>
                            <span className="block text-xs text-muted-foreground capitalize">{user.role}</span>
                        </span>
                    </button>
                </DropdownMenuTrigger>
                <DropdownMenuContent align="start" className="w-56">
                    <DropdownMenuLabel className="truncate">{user.email}</DropdownMenuLabel>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem variant="destructive" onSelect={() => router.post('/logout')}>
                        <LogOut />
                        Keluar
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    );
}
