import { writable } from 'svelte/store';
import { draftsApi } from './api';
import type {
	Borrador,
	CreateBorradorPayload,
	UpdateBorradorPayload,
	BorradorTipo,
	BorradorEstado
} from './types';
import { notificationsStore } from '$lib/features/notifications';

interface DraftsState {
	items: Borrador[];
	selected: Borrador | null;
	loading: boolean;
	error: string | null;
	filtroTipo: BorradorTipo | 'todos';
	filtroEstado: BorradorEstado | 'todos';
}

function createDraftsStore() {
	const { subscribe, set, update } = writable<DraftsState>({
		items: [],
		selected: null,
		loading: false,
		error: null,
		filtroTipo: 'todos',
		filtroEstado: 'todos'
	});

	return {
		subscribe,

		async cargar(tipo?: BorradorTipo, estado?: BorradorEstado) {
			update((s) => ({ ...s, loading: true, error: null }));
			try {
				const items = await draftsApi.getBorradores(tipo, estado);
				update((s) => ({
					...s,
					items,
					loading: false,
					filtroTipo: tipo ?? 'todos',
					filtroEstado: estado ?? 'todos'
				}));
			} catch (err: any) {
				const errorMsg = err?.message || 'Error cargando borradores';
				update((s) => ({ ...s, loading: false, error: errorMsg }));
				notificationsStore.add({ title: 'Borradores', message: errorMsg, type: 'error' });
			}
		},

		limpiarError() {
			update((s) => ({ ...s, error: null }));
		},

		async seleccionar(id: number | null) {
			if (id === null) {
				update((s) => ({ ...s, selected: null }));
				return;
			}
			update((s) => ({ ...s, loading: true }));
			try {
				const selected = await draftsApi.getBorrador(id);
				update((s) => ({ ...s, selected, loading: false }));
			} catch (err: any) {
				const errorMsg = err?.message || 'Error obteniendo detalle del borrador';
				update((s) => ({ ...s, loading: false, error: errorMsg }));
				notificationsStore.add({ title: 'Borradores', message: errorMsg, type: 'error' });
			}
		},

		async crear(payload: CreateBorradorPayload): Promise<Borrador | null> {
			update((s) => ({ ...s, loading: true, error: null }));
			try {
				const creado = await draftsApi.createBorrador(payload);
				update((s) => ({
					...s,
					items: [creado, ...s.items],
					selected: creado,
					loading: false
				}));
				notificationsStore.add({
					title: 'Documento Creado',
					message: `Documento ${creado.numero} (${creado.tipo}) creado exitosamente.`,
					type: 'success'
				});
				return creado;
			} catch (err: any) {
				const errorMsg = err?.message || 'Error creando documento';
				update((s) => ({ ...s, loading: false, error: errorMsg }));
				notificationsStore.add({ title: 'Error', message: errorMsg, type: 'error' });
				return null;
			}
		},

		async actualizar(id: number, payload: UpdateBorradorPayload): Promise<Borrador | null> {
			update((s) => ({ ...s, loading: true, error: null }));
			try {
				const actualizado = await draftsApi.updateBorrador(id, payload);
				update((s) => ({
					...s,
					items: s.items.map((b) => (b.id === id ? actualizado : b)),
					selected: s.selected?.id === id ? actualizado : s.selected,
					loading: false
				}));
				notificationsStore.add({
					title: 'Documento Actualizado',
					message: `Documento ${actualizado.numero} actualizado.`,
					type: 'success'
				});
				return actualizado;
			} catch (err: any) {
				const errorMsg = err?.message || 'Error actualizando documento';
				update((s) => ({ ...s, loading: false, error: errorMsg }));
				notificationsStore.add({ title: 'Error', message: errorMsg, type: 'error' });
				return null;
			}
		},

		async eliminar(id: number): Promise<boolean> {
			update((s) => ({ ...s, loading: true, error: null }));
			try {
				await draftsApi.deleteBorrador(id);
				update((s) => ({
					...s,
					items: s.items.filter((b) => b.id !== id),
					selected: s.selected?.id === id ? null : s.selected,
					loading: false
				}));
				notificationsStore.add({
					title: 'Documento Eliminado',
					message: 'Documento borrador eliminado.',
					type: 'info'
				});
				return true;
			} catch (err: any) {
				const errorMsg = err?.message || 'Error eliminando documento';
				update((s) => ({ ...s, loading: false, error: errorMsg }));
				notificationsStore.add({ title: 'Error', message: errorMsg, type: 'error' });
				return false;
			}
		},

		async convertirAComprobante(borradorId: number, comprobanteId: number): Promise<boolean> {
			try {
				await draftsApi.convertirAComprobante(borradorId, comprobanteId);
				update((s) => ({
					...s,
					items: s.items.map((b) =>
						b.id === borradorId ? { ...b, estado: 'convertido', comprobante_id: comprobanteId } : b
					),
					selected:
						s.selected?.id === borradorId
							? { ...s.selected, estado: 'convertido', comprobante_id: comprobanteId }
							: s.selected
				}));
				return true;
			} catch (err: any) {
				const errorMsg = err?.message || 'Error vinculando comprobante';
				notificationsStore.add({ title: 'Error', message: errorMsg, type: 'error' });
				return false;
			}
		}
	};
}

export const draftsStore = createDraftsStore();
