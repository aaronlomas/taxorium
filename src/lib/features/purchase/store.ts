import { writable } from 'svelte/store';
import { purchaseClient } from './api';
import type { Purchase, PurchaseItem } from './types';

function createPurchaseStore() {
	const { subscribe, set, update } = writable<PurchaseItem[]>([]);

	return {
		subscribe,
		add: (item: Omit<PurchaseItem, 'id'>) =>
			update((items) => [...items, { ...item, id: Date.now() }]),
		remove: (id: number) => update((items) => items.filter((i) => i.id !== id)),
		clear: () => set([])
	};
}

function createPurchasesStore() {
	const { subscribe, set } = writable<Purchase[]>([]);

	return {
		subscribe,
		load: async () => {
			try {
				const data = await purchaseClient.getPurchases();
				set(data);
			} catch (e) {
				console.error('Error loading purchases:', e);
			}
		}
	};
}

/** Líneas de la compra que se está armando en el panel de compras. */
export const purchaseStore = createPurchaseStore();

/** Compras ya registradas que se muestran en la lista de compras. */
export const purchasesStore = createPurchasesStore();

/** Compra seleccionada para editar en el modal de la lista. */
export const editingPurchase = writable<Purchase | null>(null);
