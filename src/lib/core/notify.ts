import { writable } from 'svelte/store';

export type NotifyTone = 'info' | 'success' | 'warning' | 'error';

export interface GlobalToast {
	id: string;
	tone: NotifyTone;
	title: string;
	message: string;
	duration?: number; // ms, 0 = persistente hasta cerrar manualmente
}

function createNotifyBus() {
	const { subscribe, update } = writable<GlobalToast[]>([]);

	function push(tone: NotifyTone, title: string, message: string, duration = 4000) {
		const id = `toast-${Date.now()}-${Math.random().toString(36).slice(2, 7)}`;
		update((list) => [...list, { id, tone, title, message, duration }]);
		return id;
	}

	return {
		subscribe,

		info(message: string, title = 'Informacion') {
			return push('info', title, message);
		},
		success(message: string, title = 'Exito') {
			return push('success', title, message);
		},
		warning(message: string, title = 'Aviso') {
			return push('warning', title, message);
		},
		error(message: string, title = 'Error') {
			return push('error', title, message, 0); // errores no se auto-cierran
		},
		dismiss(id: string) {
			update((list) => list.filter((t) => t.id !== id));
		},
		clear() {
			update(() => []);
		}
	};
}

/**
 * Bus global de notificaciones del sistema Taxor.
 * Cualquier plugin o modulo del core puede emitir notificaciones sin saber
 * como se renderizan. El layout principal monta un GlobalToaster que escucha este store.
 *
 * Uso:
 *   taxorNotify.info('Mesa 3 liberada');
 *   taxorNotify.error('Error al conectar con el backend');
 */
export const taxorNotify = createNotifyBus();

