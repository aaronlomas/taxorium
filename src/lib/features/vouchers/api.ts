import { ApiClient } from '$lib/core/http';
import type {
	CobranzaResumen,
	CreateCuotaPayload,
	CreatePagoPayload,
	CreateVoucherPayload,
	Cuota,
	Pago,
	Voucher,
	VoucherDetalle
} from './types';

class VoucherClient extends ApiClient {
	async getVouchers(): Promise<Voucher[]> {
		return this.request<Voucher[]>('api/vouchers', 'get_vouchers');
	}

	/** Líneas del comprobante (productos de la comanda en el caso de las NV). */
	async getVoucherDetalles(voucherId: number): Promise<VoucherDetalle[]> {
		return this.request<VoucherDetalle[]>(
			`api/vouchers/${voucherId}/detalles`,
			'get_voucher_detalles',
			{},
			undefined,
			{ id: voucherId }
		);
	}

	async getNextCorrelativo(serie: string): Promise<number> {
		return this.request<number>(
			`api/vouchers/next_correlativo/${serie}`,
			'get_next_correlativo',
			{},
			undefined,
			{ serie }
		);
	}

	async createVoucher(payload: CreateVoucherPayload): Promise<Voucher> {
		return this.request<Voucher>('api/vouchers', 'create_voucher', { method: 'POST' }, payload);
	}

	/**
	 * Digest SHA-256 del comprobante sin registrarlo. Permite pintar el QR en la
	 * vista previa; al confirmar, el hash definitivo llega en el comprobante creado.
	 */
	async previewVoucherHash(payload: CreateVoucherPayload): Promise<string> {
		return this.request<string>(
			'api/vouchers/preview_hash',
			'preview_voucher_hash',
			{ method: 'POST' },
			payload
		);
	}

	/** Saldo, cronograma de cuotas y abonos de un comprobante. */
	async getCobranza(comprobanteId: number): Promise<CobranzaResumen> {
		return this.request<CobranzaResumen>(
			`api/vouchers/${comprobanteId}/cobranza`,
			'get_cobranza',
			{},
			undefined,
			{ id: comprobanteId }
		);
	}

	async createCuota(comprobanteId: number, payload: CreateCuotaPayload): Promise<Cuota> {
		return this.request<Cuota>(
			`api/vouchers/${comprobanteId}/cuotas`,
			'create_cuota',
			{ method: 'POST' },
			payload,
			{ id: comprobanteId }
		);
	}

	async deleteCuota(cuotaId: number): Promise<void> {
		return this.request<void>(
			'api/cuotas/' + cuotaId,
			'delete_cuota',
			{ method: 'DELETE' },
			undefined,
			{
				id: cuotaId
			}
		);
	}

	async createPago(comprobanteId: number, payload: CreatePagoPayload): Promise<Pago> {
		return this.request<Pago>(
			`api/vouchers/${comprobanteId}/pagos`,
			'create_pago',
			{ method: 'POST' },
			payload,
			{ id: comprobanteId }
		);
	}

	async deletePago(pagoId: number): Promise<void> {
		return this.request<void>(
			'api/pagos/' + pagoId,
			'delete_pago',
			{ method: 'DELETE' },
			undefined,
			{
				id: pagoId
			}
		);
	}
}

export const voucherClient = new VoucherClient();
