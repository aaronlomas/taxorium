import { ApiClient } from '$lib/core/http';
import type {
	Borrador,
	CreateBorradorPayload,
	UpdateBorradorPayload,
	BorradorTipo,
	BorradorEstado
} from './types';

export class DraftsClient extends ApiClient {
	async getBorradores(tipo?: BorradorTipo, estado?: BorradorEstado): Promise<Borrador[]> {
		const params = new URLSearchParams();
		if (tipo) params.append('tipo', tipo);
		if (estado) params.append('estado', estado);
		const queryString = params.toString() ? `?${params.toString()}` : '';

		return this.request<Borrador[]>(
			`api/drafts${queryString}`,
			'get_borradores',
			{ method: 'GET' },
			undefined,
			{ tipo, estado }
		);
	}

	async getBorrador(id: number): Promise<Borrador> {
		return this.request<Borrador>(
			`api/drafts/${id}`,
			'get_borrador',
			{ method: 'GET' },
			undefined,
			{ id }
		);
	}

	async createBorrador(payload: CreateBorradorPayload): Promise<Borrador> {
		return this.request<Borrador>(
			'api/drafts',
			'create_borrador',
			{ method: 'POST' },
			payload
		);
	}

	async updateBorrador(id: number, payload: UpdateBorradorPayload): Promise<Borrador> {
		return this.request<Borrador>(
			`api/drafts/${id}`,
			'update_borrador',
			{ method: 'PUT' },
			payload,
			{ id }
		);
	}

	async deleteBorrador(id: number): Promise<void> {
		return this.request<void>(
			`api/drafts/${id}`,
			'delete_borrador',
			{ method: 'DELETE' },
			undefined,
			{ id }
		);
	}

	async convertirAComprobante(borradorId: number, comprobanteId: number): Promise<void> {
		return this.request<void>(
			`api/drafts/${borradorId}/convertir`,
			'convertir_borrador_a_comprobante',
			{ method: 'POST' },
			{ comprobante_id: comprobanteId },
			{ borrador_id: borradorId, comprobante_id: comprobanteId }
		);
	}
}

export const draftsApi = new DraftsClient();

