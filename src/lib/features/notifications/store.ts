import { writable, derived } from 'svelte/store';
import type { AppNotification, NotificationType } from './types';

function createNotificationsStore() {
	const { subscribe, update, set } = writable<AppNotification[]>([]);

	return {
		subscribe,
		add: (notif: { title: string; message: string; type?: NotificationType; source?: string }) => {
			const id = 'notif-' + Date.now() + '-' + Math.random().toString(36).slice(2, 6);
			const newNotif: AppNotification = {
				id,
				title: notif.title,
				message: notif.message,
				type: notif.type ?? 'info',
				source: notif.source ?? 'Sistema',
				timestamp: new Date(),
				read: false
			};
			update((items) => [newNotif, ...items]);
			return id;
		},
		markAsRead: (id: string) => {
			update((items) => items.map((n) => (n.id === id ? { ...n, read: true } : n)));
		},
		markAllAsRead: () => {
			update((items) => items.map((n) => ({ ...n, read: true })));
		},
		remove: (id: string) => {
			update((items) => items.filter((n) => n.id !== id));
		},
		clear: () => set([])
	};
}

export const notificationsStore = createNotificationsStore();

export const unreadNotificationsCount = derived(
	notificationsStore,
	($items) => $items.filter((n) => !n.read).length
);

