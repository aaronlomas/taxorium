import { ApiClient } from '$lib/core/http';
import type { CreatePurchasePayload, Purchase } from './types';

class PurchaseClient extends ApiClient {
	async getPurchases(): Promise<Purchase[]> {
		return this.request<Purchase[]>('api/purchases', 'get_purchases');
	}

	async createPurchase(payload: CreatePurchasePayload): Promise<Purchase> {
		return this.request<Purchase>('api/purchases', 'create_purchase', { method: 'POST' }, payload);
	}

	async updatePurchase(id: number, payload: CreatePurchasePayload): Promise<Purchase> {
		return this.request<Purchase>(
			`api/purchases/${id}`,
			'update_purchase',
			{ method: 'PUT' },
			payload,
			{ id }
		);
	}

	async deletePurchase(id: number): Promise<void> {
		return this.request<void>(
			`api/purchases/${id}`,
			'delete_purchase',
			{ method: 'DELETE' },
			undefined,
			{ id }
		);
	}
}

export const purchaseClient = new PurchaseClient();
