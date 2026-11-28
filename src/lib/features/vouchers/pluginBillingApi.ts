import { get } from 'svelte/store';
import { tenantStore } from '$lib/features/tenant';
import { formatearDireccionFiscal } from '$lib/features/company';
import { voucherClient } from './api';
import { getCompanyCertificate } from './certificateHelper';
import type { Voucher, VoucherItem } from './types';

export interface PluginVoucherCliente {
	/** Tipo de documento SUNAT ('0', '1', '6') o etiqueta común ('DNI', 'RUC', 'DOC') */
	tipoDoc?: string;
	numDoc?: string;
	nombreRazonSocial: string;
	direccion?: string;
}

export interface PluginVoucherItem {
	descripcion: string;
	cantidad: number;
	precioUnitario: number;
	/** Importe total de la línea con IGV (si se omite, se calcula: cantidad * precioUnitario) */
	total?: number;
	/** Código de unidad de medida SUNAT (por defecto 'NIU' - Unidad) */
	unidad?: string;
	/** Código de afectación al IGV Catálogo 07 (por defecto '10' - Gravado - Operación Onerosa) */
	afectacion?: string;
	/** Indica si el producto es una bolsa plástica sujeta a ICBPER */
	tieneIcbper?: boolean;
}

export interface PluginEmitirVoucherParams {
	/** Tipo de comprobante a emitir */
	tipo: 'boleta' | 'factura' | 'ticket';
	cliente: PluginVoucherCliente;
	items: PluginVoucherItem[];
	formaPago?: 'Contado' | 'Credito';
	metodoPago?: string;
	/** Monto efectivamente abonado al emitir (por defecto igual al total del comprobante) */
	pagoInicial?: number;
	moneda?: string;
	/** Serie opcional; si no se provee se utiliza B001, F001 o NV01 según el tipo */
	serie?: string;
	/** Correlativo opcional; si no se provee se consulta el siguiente disponible automáticamente */
	correlativo?: number;
	/** Fecha y hora en formato 'YYYY-MM-DD HH:mm'; si se omite, se genera la fecha y hora actual */
	fechaEmision?: string;
}

export interface PluginTenantSummary {
	ruc: string;
	razonSocial: string;
	direccion: string;
	ubigeo: string;
	telefono?: string;
	telefono2?: string;
	email?: string;
}

/**
 * Normaliza el código de tipo de documento del receptor según SUNAT (Catálogo 06):
 * - 0: Documento no domiciliado / sin documento / clientes varios
 * - 1: DNI
 * - 6: RUC
 */
function normalizarTipoDocReceptor(tipoDoc?: string, numDoc?: string): string {
	if (!tipoDoc) {
		if (numDoc && numDoc.length === 11) return '6';
		if (numDoc && numDoc.length === 8) return '1';
		return '0';
	}
	const clean = tipoDoc.trim().toUpperCase();
	if (clean === '6' || clean === 'RUC') return '6';
	if (clean === '1' || clean === 'DNI') return '1';
	return '0';
}

function generarFechaActual(): string {
	const ahora = new Date();
	const y = ahora.getFullYear();
	const m = String(ahora.getMonth() + 1).padStart(2, '0');
	const d = String(ahora.getDate()).padStart(2, '0');
	const hh = String(ahora.getHours()).padStart(2, '0');
	const mm = String(ahora.getMinutes()).padStart(2, '0');
	return `${y}-${m}-${d} ${hh}:${mm}`;
}

/**
 * Fachada de integración para plugins (Restaurante, etc.) con el núcleo de facturación de Taxorium.
 *
 * Abstrae las complejidades de:
 * 1. Acceso y validación del emisor/tenant activo.
 * 2. Carga y lectura del certificado digital (.p12) desde el almacenamiento local.
 * 3. Gestión y obtención de correlativos por serie.
 * 4. Normalización de códigos SUNAT (catálogos 06 y 07).
 */
export const pluginBillingApi = {
	/**
	 * Obtiene un resumen seguro y de solo lectura de la empresa emisora activa.
	 */
	getTenantSummary(): PluginTenantSummary {
		const { tenant } = get(tenantStore);
		if (!tenant?.ruc) {
			throw new Error('No se encontró una empresa activa configurada en Taxorium.');
		}
		return {
			ruc: tenant.ruc,
			razonSocial: tenant.razon_social ?? 'EMPRESA',
			direccion: tenant.direccion ?? '',
			ubigeo: tenant.ubigeo ?? '150101',
			telefono: tenant.telefono ?? undefined,
			telefono2: tenant.telefono2 ?? undefined,
			email: tenant.email ?? undefined
		};
	},

	/**
	 * Obtiene el siguiente correlativo para una serie dada.
	 */
	async getCorrelativo(serie: string): Promise<number> {
		try {
			return await voucherClient.getNextCorrelativo(serie);
		} catch {
			return Math.floor(Math.random() * 9000) + 1000;
		}
	},

	/**
	 * Emite y registra un comprobante en la base de datos de Taxorium y SUNAT.
	 */
	async emitirComprobante(params: PluginEmitirVoucherParams): Promise<Voucher> {
		const {
			tipo,
			cliente,
			items,
			formaPago = 'Contado',
			metodoPago = 'Efectivo',
			moneda = 'PEN'
		} = params;

		// 1. Validar empresa emisora
		const { tenant } = get(tenantStore);
		if (!tenant?.ruc) {
			throw new Error(
				'No se puede emitir el comprobante: no hay una empresa emisora configurada en Taxorium.'
			);
		}

		// 2. Validar items
		if (!items || items.length === 0) {
			throw new Error('El comprobante debe contener al menos un ítem o producto válido.');
		}

		// 3. Resolver tipos de comprobante y series según SUNAT
		let tipoDocSunat: string;
		let defaultSerie: string;

		if (tipo === 'factura') {
			tipoDocSunat = '01';
			defaultSerie = 'F001';
			const ruc = cliente.numDoc?.trim() ?? '';
			if (ruc.length !== 11) {
				throw new Error(
					'Para emitir una Factura Electrónica se requiere un RUC válido de 11 dígitos.'
				);
			}
			if (!cliente.nombreRazonSocial?.trim()) {
				throw new Error(
					'Para emitir una Factura Electrónica se requiere la Razón Social del cliente.'
				);
			}
		} else if (tipo === 'boleta') {
			tipoDocSunat = '03';
			defaultSerie = 'B001';
		} else {
			tipoDocSunat = 'NV';
			defaultSerie = 'NV01';
		}

		const serie = params.serie?.trim() || defaultSerie;

		// 4. Obtener correlativo
		const correlativo = params.correlativo ?? (await this.getCorrelativo(serie));
		const numeroComprobante = `${serie}-${String(correlativo).padStart(8, '0')}`;

		// 5. Cargar certificado digital PKCS#12 si es comprobante electrónico oficial
		let p12_bytes: number[] = [];
		let p12_password = '';
		if (tipo !== 'ticket') {
			const cert = await getCompanyCertificate();
			if (!cert.certPath) {
				throw new Error(
					'La empresa no tiene un certificado digital (.p12) configurado en Ajustes de Empresa para emitir Boletas y Facturas electrónicas.'
				);
			}
			p12_bytes = await cert.readP12Bytes();
			p12_password = cert.p12Password;
		}

		// 6. Normalizar datos del receptor
		const receptorNumDoc = cliente.numDoc?.trim() || '00000000';
		const receptorTipoDoc = normalizarTipoDocReceptor(cliente.tipoDoc, cliente.numDoc);
		const receptorNombre = cliente.nombreRazonSocial.trim() || 'Clientes Varios';

		// 7. Normalizar ítems
		const voucherItems: VoucherItem[] = items.map((it) => {
			const total = it.total ?? Math.round(it.cantidad * it.precioUnitario * 100) / 100;
			return {
				descripcion: it.descripcion,
				cantidad: it.cantidad,
				precio_unitario: it.precioUnitario,
				total,
				unidad: it.unidad || 'NIU',
				afectacion: it.afectacion || '10',
				tiene_icbper: it.tieneIcbper ?? false
			};
		});

		const totalComprobante = voucherItems.reduce((acc, it) => acc + it.total, 0);
		const pagoInicial = params.pagoInicial ?? totalComprobante;
		const fechaEmision = params.fechaEmision || generarFechaActual();

		// 8. Delegar al núcleo de vouchers de Taxorium
		return voucherClient.createVoucher({
			fecha_de_emision: fechaEmision,
			cliente: receptorNombre,
			numero_comprobante: numeroComprobante,
			serie,
			correlativo,
			tipo_comprobante: tipoDocSunat,
			moneda,
			forma_pago: formaPago,
			metodo_pago: metodoPago,
			pago_inicial: pagoInicial,
			emisor_ruc: tenant.ruc,
			emisor_razon_social: tenant.razon_social ?? 'EMPRESA',
			emisor_ubigeo: tenant.ubigeo ?? '150101',
			emisor_direccion: formatearDireccionFiscal(tenant),
			receptor_tipo_doc: receptorTipoDoc,
			receptor_num_doc: receptorNumDoc,
			tipo_operacion: '0101',
			items: voucherItems,
			tasa_icbper: 0.5,
			p12_bytes,
			p12_password
		});
	}
};
