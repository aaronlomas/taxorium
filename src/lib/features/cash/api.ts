import { ApiClient } from '$lib/core/http';
import type {
	AbrirCajaPayload,
	ActualizarCajaTerminalPayload,
	CajaMovimiento,
	CajaSesion,
	CajaTerminal,
	CerrarCajaPayload,
	CrearCajaTerminalPayload,
	CrearMovimientoPayload,
	ResumenCaja
} from './types';

class CashClient extends ApiClient {
	async getSesionActiva(): Promise<CajaSesion | null> {
		return this.request<CajaSesion | null>('api/caja/activa', 'get_sesion_caja_activa');
	}

	async abrirCaja(payload: AbrirCajaPayload): Promise<CajaSesion> {
		return this.request<CajaSesion>('api/caja/abrir', 'abrir_caja', { method: 'POST' }, payload);
	}

	async cerrarCaja(payload: CerrarCajaPayload): Promise<CajaSesion> {
		return this.request<CajaSesion>('api/caja/cerrar', 'cerrar_caja', { method: 'POST' }, payload);
	}

	async registrarMovimiento(payload: CrearMovimientoPayload): Promise<CajaMovimiento> {
		return this.request<CajaMovimiento>(
			'api/caja/movimientos',
			'registrar_movimiento_caja',
			{ method: 'POST' },
			payload
		);
	}

	async getMovimientos(sesionId: number): Promise<CajaMovimiento[]> {
		return this.request<CajaMovimiento[]>(
			`api/caja/movimientos/${sesionId}`,
			'get_movimientos_caja',
			{},
			undefined,
			{ sesionId, sesion_id: sesionId }
		);
	}

	async getHistorial(limit = 30): Promise<CajaSesion[]> {
		return this.request<CajaSesion[]>('api/caja/historial', 'get_historial_cajas', {}, undefined, {
			limit
		});
	}

	async getSesiones(fechaInicio?: string, fechaFin?: string): Promise<CajaSesion[]> {
		const params = new URLSearchParams();
		if (fechaInicio) params.set('fechaInicio', fechaInicio);
		if (fechaFin) params.set('fechaFin', fechaFin);
		const query = params.toString();
		const endpoint = query ? `api/caja/sesiones?${query}` : 'api/caja/sesiones';
		return this.request<CajaSesion[]>(endpoint, 'get_sesiones_caja', {}, undefined, {
			fechaInicio,
			fechaFin,
			fecha_inicio: fechaInicio,
			fecha_fin: fechaFin
		});
	}

	async deleteSesion(id: number): Promise<void> {
		await this.request<null>(
			`api/caja/sesiones/${id}`,
			'delete_sesion_caja',
			{ method: 'DELETE' },
			undefined,
			{ id }
		);
	}

	async getResumen(sesionId: number): Promise<ResumenCaja> {
		return this.request<ResumenCaja>(
			`api/caja/resumen/${sesionId}`,
			'get_resumen_caja',
			{},
			undefined,
			{ sesionId, sesion_id: sesionId }
		);
	}

	async getCajas(): Promise<CajaTerminal[]> {
		return this.request<CajaTerminal[]>('api/caja/cajas', 'get_cajas');
	}

	async createCaja(payload: CrearCajaTerminalPayload): Promise<CajaTerminal> {
		return this.request<CajaTerminal>('api/caja/cajas', 'create_caja', { method: 'POST' }, payload);
	}

	async updateCaja(id: number, payload: ActualizarCajaTerminalPayload): Promise<CajaTerminal> {
		return this.request<CajaTerminal>(
			`api/caja/cajas/${id}`,
			'update_caja',
			{ method: 'PUT' },
			payload,
			{ id }
		);
	}

	async deleteCaja(id: number): Promise<void> {
		await this.request<null>(
			`api/caja/cajas/${id}`,
			'delete_caja',
			{ method: 'DELETE' },
			undefined,
			{
				id
			}
		);
	}
}

export const cashClient = new CashClient();
