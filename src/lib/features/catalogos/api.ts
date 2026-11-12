import { ApiClient } from '$lib/core/http';
import type {
	Afectacion,
	CreateSeriePayload,
	Moneda,
	Serie,
	Sede,
	TipoComprobante,
	TipoOperacion,
	TipoPago,
	Ubigeo,
	Unidad,
	UpdateSedePayload
} from './types';

class CatalogoClient extends ApiClient {
	async getMonedas(): Promise<Moneda[]> {
		return this.request<Moneda[]>('api/monedas', 'get_monedas');
	}

	async getUnidades(): Promise<Unidad[]> {
		return this.request<Unidad[]>('api/unidades', 'get_unidades');
	}

	async getSedes(): Promise<Sede[]> {
		return this.request<Sede[]>('api/sedes', 'get_sedes');
	}

	async updateSede(id: number, payload: UpdateSedePayload): Promise<Sede> {
		return this.request<Sede>(`api/sedes/${id}`, 'update_sede', { method: 'PUT' }, payload, {
			id
		});
	}

	async getAfectacionesVenta(): Promise<Afectacion[]> {
		return this.request<Afectacion[]>('api/afectaciones/venta', 'get_afectaciones_venta');
	}

	async getAfectacionesCompra(): Promise<Afectacion[]> {
		return this.request<Afectacion[]>('api/afectaciones/compra', 'get_afectaciones_compra');
	}

	async getTiposOperacion(): Promise<TipoOperacion[]> {
		return this.request<TipoOperacion[]>('api/tipos_operacion', 'get_tipos_operacion');
	}

	async getTiposPago(): Promise<TipoPago[]> {
		return this.request<TipoPago[]>('api/tipos_pago', 'get_tipos_pago');
	}

	async getTiposComprobante(): Promise<TipoComprobante[]> {
		return this.request<TipoComprobante[]>('api/tipos_comprobante', 'get_tipos_comprobante');
	}

	async getUbigeos(): Promise<Ubigeo[]> {
		return this.request<Ubigeo[]>('api/ubigeos', 'get_ubigeos');
	}

	async getSeries(): Promise<Serie[]> {
		return this.request<Serie[]>('api/series', 'get_series');
	}

	async createSerie(payload: CreateSeriePayload): Promise<Serie> {
		return this.request<Serie>('api/series', 'create_serie', { method: 'POST' }, payload);
	}

	async updateSerie(id: number, payload: CreateSeriePayload): Promise<Serie> {
		return this.request<Serie>(`api/series/${id}`, 'update_serie', { method: 'PUT' }, payload, {
			id
		});
	}

	async deleteSerie(id: number): Promise<void> {
		return this.request<void>(`api/series/${id}`, 'delete_serie', { method: 'DELETE' }, undefined, {
			id
		});
	}
}

export const catalogoClient = new CatalogoClient();
