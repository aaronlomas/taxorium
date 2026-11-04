import { writable } from 'svelte/store';
import { inventoryClient } from './api';
import type { StockStatus, InventoryMovement } from './types';

function createStockStore() {
	const { subscribe, set } = writable<StockStatus[]>([]);

	return {
		subscribe,
		load: async () => {
			try {
				const data = await inventoryClient.getStockStatus();
				set(data);
			} catch (e) {
				console.error('Error cargando estado de stock:', e);
			}
		}
	};
}

function createMovementsStore() {
	const { subscribe, set } = writable<InventoryMovement[]>([]);

	return {
		subscribe,
		load: async (productId?: number) => {
			try {
				const data = await inventoryClient.getMovements(productId);
				set(data);
			} catch (e) {
				console.error('Error cargando movimientos de inventario:', e);
			}
		}
	};
}

export const stockStore = createStockStore();
export const movementsStore = createMovementsStore();
