import { invoke } from '@tauri-apps/api/core';
import { get } from 'svelte/store';
import { ApiClient } from '$lib/core/http';
import { configStore } from '$lib/integrations/tauri/nodeConfig';
import type {
	CreateSellerPayload,
	LoginSellerPayload,
	LoginSellerResponse,
	Seller,
	UpdateSellerPayload
} from './types';

class SellerClient extends ApiClient {
	async getSellers(): Promise<Seller[]> {
		return this.request<Seller[]>('api/sellers', 'get_sellers');
	}

	/** Lista mínima para la pantalla de login de una caja (sin sesión aún). */
	async getPublicSellers(): Promise<Seller[]> {
		return this.request<Seller[]>('api/sellers/public', 'get_public_sellers');
	}

	/** Vendedor de la sesión actual, con sus permisos actualizados. */
	async getMe(): Promise<Seller> {
		if (get(configStore).role !== 'client') {
			throw new Error('Solo disponible en cajas.');
		}
		return this.request<Seller>('api/sellers/me', 'get_sellers');
	}

	async createSeller(payload: CreateSellerPayload): Promise<Seller> {
		return this.request<Seller>('api/sellers', 'create_seller', { method: 'POST' }, payload);
	}

	async updateSeller(id: number, payload: UpdateSellerPayload): Promise<Seller> {
		return this.request<Seller>(`api/sellers/${id}`, 'update_seller', { method: 'PUT' }, payload, {
			id
		});
	}

	async deleteSeller(id: number): Promise<void> {
		return this.request<void>(
			`api/sellers/${id}`,
			'delete_seller',
			{ method: 'DELETE' },
			undefined,
			{ id }
		);
	}

	async loginSeller(payload: LoginSellerPayload): Promise<LoginSellerResponse> {
		return this.request<LoginSellerResponse>(
			'api/sellers/login',
			'login_seller',
			{ method: 'POST' },
			payload
		);
	}

	/**
	 * Descifra la contraseña de un vendedor.
	 *
	 * Solo se ejecuta en el servidor, por IPC: las contraseñas nunca viajan por
	 * la red local. Una caja no tiene la clave del equipo que las cifró.
	 */
	async getSellerPassword(id: number): Promise<string> {
		if (get(configStore).role !== 'server') {
			throw new Error(
				'Solo el servidor principal puede consultar las contraseñas de los vendedores.'
			);
		}
		return invoke<string>('get_seller_password', { id });
	}
}

export const sellerClient = new SellerClient();
