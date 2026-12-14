import { writable, derived } from 'svelte/store';
import type { AppNotification, NotificationType } from './types';

function createNotificationsStore() {
	const { subscribe, update, set } = writable<AppNotification[]>([]);

	return {
		subscribe,
		add: (notif: { title: string; message: string; type?: NotificationType; source?: string }) => {
			const ahora = Date.now();
			const title = notif.title;
			const message = notif.message;
			const type = notif.type ?? 'info';
			const source = notif.source ?? 'Sistema';
			let id = '';

			update((items) => {
				// Varias fuentes (realtime + sondeo HTTP, reintentos, etc.) pueden
				// emitir el mismo aviso casi a la vez. Evita duplicados recientes
				// en la campanita sin bloquear notificaciones legítimas posteriores.
				const duplicada = items.find(
					(n) =>
						!n.read &&
						n.title === title &&
						n.message === message &&
						n.type === type &&
						n.source === source &&
						ahora - n.timestamp.getTime() < 10_000
				);
				if (duplicada) {
					id = duplicada.id;
					return items;
				}

				const newNotif: AppNotification = {
					id: 'notif-' + ahora + '-' + Math.random().toString(36).slice(2, 6),
					title,
					message,
					type,
					source,
					timestamp: new Date(ahora),
					read: false
				};
				id = newNotif.id;
				return [newNotif, ...items];
			});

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
