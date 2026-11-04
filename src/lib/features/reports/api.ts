import { ApiClient } from '$lib/core/http';
import type {
	VentasPeriodo,
	TopProducto,
	EstadoCpe,
	RegistroVentasSire,
	AgrupacionPeriodo
} from './types';

class ReportsClient extends ApiClient {
	async getVentasPeriodo(
		fechaInicio?: string,
		fechaFin?: string,
		agrupacion: AgrupacionPeriodo = 'mes'
	): Promise<VentasPeriodo[]> {
		return this.request<VentasPeriodo[]>(
			'api/reports/ventas_periodo',
			'get_ventas_periodo',
			{},
			undefined,
			{ fechaInicio, fechaFin, agrupacion }
		);
	}

	async getTopProductos(
		fechaInicio?: string,
		fechaFin?: string,
		limite = 20
	): Promise<TopProducto[]> {
		return this.request<TopProducto[]>(
			'api/reports/top_productos',
			'get_top_productos',
			{},
			undefined,
			{ fechaInicio, fechaFin, limite }
		);
	}

	async getEstadoCpe(fechaInicio?: string, fechaFin?: string): Promise<EstadoCpe[]> {
		return this.request<EstadoCpe[]>(
			'api/reports/estado_cpe',
			'get_estado_cpe',
			{},
			undefined,
			{ fechaInicio, fechaFin }
		);
	}

	async getRegistroVentasSire(
		fechaInicio?: string,
		fechaFin?: string
	): Promise<RegistroVentasSire[]> {
		return this.request<RegistroVentasSire[]>(
			'api/reports/registro_ventas_sire',
			'get_registro_ventas_sire',
			{},
			undefined,
			{ fechaInicio, fechaFin }
		);
	}

	async getVentasMetodoPago(
		fechaInicio?: string,
		fechaFin?: string
	): Promise<import('./types').VentasMetodoPago[]> {
		return this.request<import('./types').VentasMetodoPago[]>(
			'api/reports/ventas_metodo_pago',
			'get_ventas_metodo_pago',
			{},
			undefined,
			{ fechaInicio, fechaFin }
		);
	}

	async getAnulacionesCpe(
		fechaInicio?: string,
		fechaFin?: string
	): Promise<import('./types').AnulacionCpe[]> {
		return this.request<import('./types').AnulacionCpe[]>(
			'api/reports/anulaciones_cpe',
			'get_anulaciones_cpe',
			{},
			undefined,
			{ fechaInicio, fechaFin }
		);
	}

	async getAuditoriaStock(
		fechaInicio?: string,
		fechaFin?: string
	): Promise<import('./types').AuditoriaStock[]> {
		return this.request<import('./types').AuditoriaStock[]>(
			'api/reports/auditoria_stock',
			'get_auditoria_stock',
			{},
			undefined,
			{ fechaInicio, fechaFin }
		);
	}

	async getRotacionKardex(
		fechaInicio?: string,
		fechaFin?: string
	): Promise<import('./types').RotacionKardex[]> {
		return this.request<import('./types').RotacionKardex[]>(
			'api/reports/rotacion_kardex',
			'get_rotacion_kardex',
			{},
			undefined,
			{ fechaInicio, fechaFin }
		);
	}
}

export const reportsClient = new ReportsClient();
