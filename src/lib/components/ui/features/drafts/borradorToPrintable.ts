import { get } from 'svelte/store';
import { tenantStore } from '$lib/features/tenant';
import { formatearDireccionFiscal } from '$lib/features/company';
import { resolveCompanyLogoUrl } from '$lib/features/companyLogo';
import { draftsApi } from '$lib/core/drafts/api';
import type { Borrador, BorradorTipo } from '$lib/core/drafts/types';
import type { PrintableInvoiceData } from '$lib/components/ui/features/print/invoice/invoiceTypes';
import {
	getTemplateKindForVoucher,
	readStoredLogoLayout
} from '$lib/components/ui/features/print/invoice/logoLayout';
import { readStoredTextHeaderLayout } from '$lib/components/ui/features/print/invoice/textHeaderLayout';
import { readStoredVoucherFringeLayout } from '$lib/components/ui/features/print/invoice/voucherFringeLayout';
import { readStoredSalesDataLayout } from '$lib/components/ui/features/print/invoice/salesDataLayout';
import { readStoredSalesDetailsLayout } from '$lib/components/ui/features/print/invoice/salesDetailsLayout';
import { readStoredTotalsLayout } from '$lib/components/ui/features/print/invoice/totalsLayout';
import { readStoredFooterLayout } from '$lib/components/ui/features/print/invoice/footerLayout';
import { resolveSedeDisplay } from '$lib/components/ui/features/print/invoice/sedeLabel';
import { formatAmountInWords } from '$lib/components/ui/features/print/invoice/amountToText';
import { formatFecha } from '$lib/components/ui/features/vouchers/state/voucherContext';

const TIPO_DOCUMENTO_LABELS: Record<BorradorTipo, string> = {
	cotizacion: 'COTIZACIÓN',
	proforma: 'PROFORMA',
	pedido: 'NOTA DE PEDIDO',
	preventa: 'PREVENTA',
	borrador: 'BORRADOR'
};

export function resolverTipoDocumentoCliente(
	tipoDoc?: string | null,
	numDoc?: string | null
): string {
	if (!tipoDoc && !numDoc) return '-';
	const td = (tipoDoc ?? '').trim().toUpperCase();
	if (td === '6' || td === 'RUC') return 'RUC';
	if (td === '1' || td === 'DNI') return 'DNI';
	if (td === '4' || td === 'CE' || td.includes('EXTRANJERIA')) return 'CARNET EXT.';
	if (td === '7' || td === 'PASAPORTE') return 'PASAPORTE';
	if (numDoc) {
		const nd = numDoc.trim();
		if (nd.length === 11) return 'RUC';
		if (nd.length === 8) return 'DNI';
	}
	return td || '-';
}

export function obtenerEtiquetaTipoBorrador(tipo: BorradorTipo): string {
	return TIPO_DOCUMENTO_LABELS[tipo] ?? tipo.toUpperCase();
}

/**
 * Convierte un Borrador (cotización, proforma, pedido, preventa)
 * a la estructura PrintableInvoiceData para renderizado e impresión en InvoiceTemplate.
 */
export async function borradorToPrintable(
	borrador: Borrador,
	paperFormat: 'a4' | 'ticket80mm' = 'a4'
): Promise<PrintableInvoiceData> {
	let tenant = get(tenantStore).tenant;
	if (!tenant) {
		try {
			tenant = await tenantStore.load();
		} catch {
			// Continúa con valores por defecto
		}
	}

	let currentBorrador = borrador;
	if (
		(!currentBorrador.detalles || currentBorrador.detalles.length === 0) &&
		typeof window !== 'undefined'
	) {
		try {
			const full = await draftsApi.getBorrador(borrador.id);
			if (full) {
				currentBorrador = full;
			}
		} catch {
			// Si falla o no hay conexión backend, mantiene los datos existentes
		}
	}

	const tipoComprobante = obtenerEtiquetaTipoBorrador(currentBorrador.tipo);
	const templateKind = getTemplateKindForVoucher(currentBorrador.numero ?? '', paperFormat);

	const detalles = currentBorrador.detalles ?? [];
	const items =
		detalles.length > 0
			? detalles.map((d) => ({
					cantidad: d.cantidad,
					unidad: d.codigo_unidad || 'NIU',
					descripcion: d.descripcion,
					precio_unitario: d.precio_unitario,
					total: d.total
				}))
			: [
					{
						cantidad: 1,
						unidad: 'NIU',
						descripcion: `Total ${tipoComprobante} ${currentBorrador.numero}`,
						precio_unitario: currentBorrador.total,
						total: currentBorrador.total
					}
				];

	let gravado = currentBorrador.gravado ?? 0;
	let igv = currentBorrador.igv ?? 0;
	let exonerado = currentBorrador.exonerado ?? 0;
	let inafecto = currentBorrador.inafecto ?? 0;
	const total = currentBorrador.total ?? 0;

	if (total > 0 && gravado === 0 && igv === 0 && exonerado === 0 && inafecto === 0) {
		exonerado = total;
	}

	const moneda = currentBorrador.moneda || 'PEN';
	const tipoDocCliente = resolverTipoDocumentoCliente(
		currentBorrador.cliente_tipo_doc,
		currentBorrador.cliente_num_doc
	);

	return {
		formato: paperFormat === 'ticket80mm' ? 'TICKET' : 'A4',
		tipo_comprobante: tipoComprobante,
		serie_correlativo: currentBorrador.numero,
		fecha_emision: formatFecha(currentBorrador.fecha_emision),
		tipo_cambio: currentBorrador.tipo_cambio ?? undefined,
		empresa: {
			ruc: tenant?.ruc ?? '',
			razon_social: tenant?.razon_social ?? 'EMPRESA',
			direccion: formatearDireccionFiscal(tenant),
			sede: resolveSedeDisplay(currentBorrador.codigo_sede),
			ubigeo: tenant?.ubigeo ?? '',
			telefono: tenant?.telefono ?? undefined,
			telefono2: tenant?.telefono2 ?? undefined,
			email: tenant?.email ?? undefined,
			logo_url: resolveCompanyLogoUrl(tenant ?? undefined),
			logo_layout: readStoredLogoLayout(templateKind),
			text_header_layout: readStoredTextHeaderLayout(templateKind),
			voucher_fringe_layout: readStoredVoucherFringeLayout(templateKind),
			sales_data_layout: readStoredSalesDataLayout(templateKind),
			sales_details_layout: readStoredSalesDetailsLayout(templateKind),
			totals_layout: readStoredTotalsLayout(templateKind),
			footer_layout: readStoredFooterLayout(templateKind)
		},
		cliente: {
			tipo_doc: tipoDocCliente,
			num_doc: currentBorrador.cliente_num_doc || '-',
			nombre_o_razon_social: currentBorrador.cliente_nombre || 'CLIENTES VARIOS',
			direccion: currentBorrador.cliente_direccion ?? undefined
		},
		items,
		totales: {
			moneda,
			gravado,
			igv,
			exonerado,
			inafecto,
			total,
			total_letras: formatAmountInWords(total, moneda)
		},
		forma_pago: currentBorrador.forma_pago || 'Contado',
		estado_pago:
			currentBorrador.estado === 'aprobado'
				? 'Aprobado'
				: currentBorrador.estado === 'convertido'
					? 'Convertido a comprobante'
					: currentBorrador.estado === 'rechazado'
						? 'Rechazado'
						: currentBorrador.estado === 'anulado'
							? 'Anulado'
							: 'Pendiente',
		resolucion_sunat:
			'Documento comercial interno sin valor tributario. No válido como comprobante de pago electrónico.'
	};
}
