import { ApiClient } from '$lib/core/http';
import type { StockStatus, InventoryMovement, CreateMovementPayload } from './types';

class InventoryClient extends ApiClient {
	async getStockStatus(): Promise<StockStatus[]> {
		return this.request<StockStatus[]>('api/inventory/stock', 'get_stock_status');
	}

	async getMovements(productId?: number): Promise<InventoryMovement[]> {
		return this.request<InventoryMovement[]>(
			'api/inventory/movements',
			'get_inventory_movements',
			{},
			undefined,
			productId !== undefined ? { productId } : {}
		);
	}

	async createMovement(payload: CreateMovementPayload): Promise<InventoryMovement> {
		return this.request<InventoryMovement>(
			'api/inventory/movements',
			'create_inventory_movement',
			{ method: 'POST' },
			payload
		);
	}
}

export const inventoryClient = new InventoryClient();
