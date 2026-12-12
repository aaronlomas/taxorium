import { invoke } from '@tauri-apps/api/core';
import { get } from 'svelte/store';
import { tenantStore } from '$lib/features/tenant';
import { formatearDireccionFiscal } from '$lib/features/company';
import { resolveCompanyLogoUrl } from '$lib/features/companyLogo';
import { voucherClient, type Voucher } from '$lib/features/vouchers';
import { clienteTieneDocumento } from '$lib/features/customers';
import type { PrintableInvoiceData } from '$lib/components/ui/features/print/invoice/invoiceTypes';
import { extractDigestValue } from '$lib/components/ui/features/print/invoice/invoiceQr';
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

/**
 * Convierte un Voucher registrado en la base de datos a la estructura unificada
 * PrintableInvoiceData requerida por InvoiceTemplate y VoucherPreviewModal.
 */
export async function voucherToPrintable(
	voucher: Voucher,
	paperFormat: 'a4' | 'ticket80mm' = 'a4'
): Promise<PrintableInvoiceData> {
	let tenant = get(tenantStore).tenant;
	if (!tenant) {
		try {
			tenant = await tenantStore.load();
		} catch {
			// Continúa con valores por defecto si no se puede cargar el tenant
		}
	}

	const num = voucher.numero_comprobante?.toUpperCase() ?? '';
	const isNotaCredito = num.startsWith('FC') || num.startsWith('BC');
	const isNotaDebito = num.startsWith('FD') || num.startsWith('BD');
	const isNotaVenta =
		num.startsWith('NV') || (num.startsWith('N') && !isNotaCredito && !isNotaDebito);

	let parsedItems: PrintableInvoiceData['items'] | null = null;
	let parsedCliente: PrintableInvoiceData['cliente'] | null = null;
	let parsedFormaPago: string | undefined = undefined;
	let parsedHash: string | undefined = undefined;
	let parsedGravado: number | undefined = undefined;
	let parsedIgv: number | undefined = undefined;
	let parsedExonerado: number | undefined = undefined;
	let parsedInafecto: number | undefined = undefined;
	let parsedGratuito: number | undefined = undefined;
	let parsedIcbper: number | undefined = undefined;
	let parsedSede: string | undefined = undefined;

	// Intentar obtener y parsear el XML firmado para comprobantes electrónicos SUNAT
	if (!isNotaVenta) {
		try {
			const xmlBytes = await invoke<number[]>('descargar_documento_sunat', {
				voucherId: voucher.id,
				tipo: 'XML'
			});
			if (xmlBytes && xmlBytes.length > 0) {
				const xmlStr = new TextDecoder().decode(new Uint8Array(xmlBytes));
				const parser = new DOMParser();
				const xmlDoc = parser.parseFromString(xmlStr, 'application/xml');

				parsedHash = extractDigestValue(xmlStr) || undefined;
				parsedSede =
					xmlDoc.getElementsByTagNameNS('*', 'AddressTypeCode')[0]?.textContent?.trim() ||
					undefined;

				// Extraer subtotales de impuestos del bloque principal cac:TaxTotal
				const taxTotals = xmlDoc.getElementsByTagNameNS('*', 'TaxTotal');
				if (taxTotals.length > 0) {
					const mainTaxTotal = taxTotals[0];
					const subtotals = mainTaxTotal.getElementsByTagNameNS('*', 'TaxSubtotal');
					for (let i = 0; i < subtotals.length; i++) {
						const sub = subtotals[i];
						const schemeId = sub.getElementsByTagNameNS('*', 'ID')[0]?.textContent?.trim();
						const taxable = parseFloat(
							sub.getElementsByTagNameNS('*', 'TaxableAmount')[0]?.textContent?.trim() || '0'
						);
						const tax = parseFloat(
							sub.getElementsByTagNameNS('*', 'TaxAmount')[0]?.textContent?.trim() || '0'
						);

						if (schemeId === '1000') {
							parsedGravado = (parsedGravado ?? 0) + taxable;
							parsedIgv = (parsedIgv ?? 0) + tax;
						} else if (schemeId === '9997') {
							parsedExonerado = (parsedExonerado ?? 0) + taxable;
						} else if (schemeId === '9998') {
							parsedInafecto = (parsedInafecto ?? 0) + taxable;
						} else if (schemeId === '9996') {
							parsedGratuito = (parsedGratuito ?? 0) + taxable;
						} else if (schemeId === '7152') {
							// ICBPER: tributo propio, no forma parte de ninguna base imponible.
							parsedIcbper = (parsedIcbper ?? 0) + tax;
						}
					}
				}

				const customerParty = xmlDoc.getElementsByTagNameNS('*', 'AccountingCustomerParty')[0];
				if (customerParty) {
					const idEl = customerParty.getElementsByTagNameNS('*', 'ID')[0];
					const nameEl = customerParty.getElementsByTagNameNS('*', 'RegistrationName')[0];
					const schemeId = idEl?.getAttribute('schemeID') ?? '1';
					const numDoc = idEl?.textContent?.trim() ?? '';
					const sinDocumento = !clienteTieneDocumento(schemeId, numDoc);
					parsedCliente = {
						tipo_doc: sinDocumento
							? '-'
							: schemeId === '6'
								? 'RUC'
								: schemeId === '4'
									? 'RUC Ext.'
									: schemeId === '7'
										? 'Pasaporte'
										: 'DNI',
						num_doc: sinDocumento ? '' : numDoc,
						nombre_o_razon_social: nameEl?.textContent?.trim() ?? voucher.cliente
					};
				}

				const paymentTerms = xmlDoc.getElementsByTagNameNS('*', 'PaymentTerms');
				for (let i = 0; i < paymentTerms.length; i++) {
					const meansId = paymentTerms[i].getElementsByTagNameNS('*', 'PaymentMeansID')[0];
					if (meansId?.textContent) {
						parsedFormaPago = meansId.textContent.trim();
						break;
					}
				}

				const lines =
					xmlDoc.getElementsByTagNameNS('*', 'InvoiceLine').length > 0
						? xmlDoc.getElementsByTagNameNS('*', 'InvoiceLine')
						: xmlDoc.getElementsByTagNameNS('*', 'CreditNoteLine').length > 0
							? xmlDoc.getElementsByTagNameNS('*', 'CreditNoteLine')
							: xmlDoc.getElementsByTagNameNS('*', 'DebitNoteLine');

				if (lines.length > 0) {
					parsedItems = [];
					for (let i = 0; i < lines.length; i++) {
						const line = lines[i];
						const qtyEl =
							line.getElementsByTagNameNS('*', 'InvoicedQuantity')[0] ??
							line.getElementsByTagNameNS('*', 'CreditedQuantity')[0] ??
							line.getElementsByTagNameNS('*', 'DebitedQuantity')[0];
						const descEl = line.getElementsByTagNameNS('*', 'Description')[0];
						const priceEl = line.getElementsByTagNameNS('*', 'PriceAmount')[0];
						const totalEl = line.getElementsByTagNameNS('*', 'LineExtensionAmount')[0];

						parsedItems.push({
							cantidad: qtyEl ? parseFloat(qtyEl.textContent?.trim() || '1') : 1,
							unidad: qtyEl?.getAttribute('unitCode') || 'NIU',
							descripcion: descEl?.textContent?.trim() || `Item ${i + 1}`,
							precio_unitario: priceEl ? parseFloat(priceEl.textContent?.trim() || '0') : 0,
							total: totalEl ? parseFloat(totalEl.textContent?.trim() || '0') : 0
						});
					}
				}
			}
		} catch {
			// Comprobante sin XML firmado disponible (se obtienen los ítems de la base de datos)
		}
	}

	// Consultar detalles de la base de datos para afinar afectaciones si el XML no especificó subtotales
	if (
		!parsedItems ||
		parsedItems.length === 0 ||
		(parsedExonerado === undefined && parsedInafecto === undefined && parsedGravado === undefined)
	) {
		try {
			const detalles = await voucherClient.getVoucherDetalles(voucher.id);
			if (detalles && detalles.length > 0) {
				let detGravado = 0;
				let detIgv = 0;
				let detExonerado = 0;
				let detInafecto = 0;
				let detGratuito = 0;

				for (const d of detalles) {
					const af = (d.afectacion || '20').trim();
					if (
						[
							'11',
							'12',
							'13',
							'14',
							'15',
							'16',
							'17',
							'21',
							'31',
							'32',
							'33',
							'34',
							'35',
							'36'
						].includes(af)
					) {
						detGratuito += d.total;
					} else if (af.startsWith('2')) {
						detExonerado += d.total;
					} else if (af.startsWith('3') || af.startsWith('4')) {
						detInafecto += d.total;
					} else {
						const igvItem = Math.round(d.total * (0.18 / 1.18) * 100) / 100;
						const baseItem = Math.round((d.total - igvItem) * 100) / 100;
						detGravado += baseItem;
						detIgv += igvItem;
					}
				}

				if (parsedGravado === undefined && detGravado > 0) parsedGravado = detGravado;
				if (parsedIgv === undefined && detIgv > 0) parsedIgv = detIgv;
				if (parsedExonerado === undefined && detExonerado > 0) parsedExonerado = detExonerado;
				if (parsedInafecto === undefined && detInafecto > 0) parsedInafecto = detInafecto;
				if (parsedGratuito === undefined && detGratuito > 0) parsedGratuito = detGratuito;

				if (!parsedItems || parsedItems.length === 0) {
					parsedItems = detalles.map((d) => ({
						cantidad: d.cantidad,
						unidad: d.unidad || 'NIU',
						descripcion: d.descripcion,
						precio_unitario: d.precio_unitario,
						total: d.total
					}));
				}
			}
		} catch {
			// Sin detalles guardados
		}
	}

	const gravadoFinal = parsedGravado ?? voucher.gravado ?? 0;
	const igvFinal = parsedIgv ?? voucher.igv ?? 0;
	let exoneradoFinal = parsedExonerado ?? 0;
	const inafectoFinal = parsedInafecto ?? 0;
	const gratuitoFinal = parsedGratuito ?? 0;

	// Si el comprobante tiene total pero gravado e igv están en 0, y no se detectó exonerado ni inafecto,
	// significa que es una operación no gravada (exonerada por defecto según el catálogo de productos)
	if (
		voucher.total > 0 &&
		gravadoFinal === 0 &&
		igvFinal === 0 &&
		exoneradoFinal === 0 &&
		inafectoFinal === 0
	) {
		exoneradoFinal = voucher.total;
	}

	// Etiqueta del tipo de comprobante
	const tipo_comprobante = isNotaVenta
		? 'NOTA DE VENTA'
		: isNotaCredito
			? 'NOTA DE CRÉDITO ELECTRÓNICA'
			: isNotaDebito
				? 'NOTA DE DÉBITO ELECTRÓNICA'
				: num.startsWith('F')
					? 'FACTURA ELECTRÓNICA'
					: num.startsWith('B')
						? 'BOLETA DE VENTA ELECTRÓNICA'
						: 'COMPROBANTE ELECTRÓNICO';

	const templateKind = getTemplateKindForVoucher(voucher.numero_comprobante ?? '', paperFormat);

	return {
		formato: paperFormat === 'ticket80mm' ? 'TICKET' : 'A4',
		tipo_comprobante,
		serie_correlativo: voucher.numero_comprobante,
		fecha_emision: formatFecha(voucher.fecha_de_emision),
		tipo_cambio: voucher.tipo_cambio ?? undefined,
		empresa: {
			ruc: tenant?.ruc ?? '',
			razon_social: tenant?.razon_social ?? 'EMPRESA',
			direccion: formatearDireccionFiscal(tenant),
			sede: resolveSedeDisplay(parsedSede),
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
		cliente: parsedCliente ?? {
			tipo_doc: num.startsWith('F') ? 'RUC' : '-',
			num_doc: '',
			nombre_o_razon_social: voucher.cliente || 'CLIENTES VARIOS'
		},
		items:
			parsedItems && parsedItems.length > 0
				? parsedItems
				: [
						{
							cantidad: 1,
							unidad: 'NIU',
							descripcion: `Total comprobante ${voucher.numero_comprobante}`,
							precio_unitario: voucher.gravado || voucher.total,
							total: voucher.gravado || voucher.total
						}
					],
		totales: {
			moneda: voucher.moneda,
			gravado: gravadoFinal,
			igv: igvFinal,
			exonerado: exoneradoFinal,
			inafecto: inafectoFinal,
			gratuito: gratuitoFinal,
			icbper: parsedIcbper ?? 0,
			total: voucher.total,
			total_letras: formatAmountInWords(voucher.total, voucher.moneda)
		},
		forma_pago: parsedFormaPago ?? voucher.forma_pago ?? 'Contado',
		estado_pago:
			voucher.estado_pago === 'pagado'
				? 'Pagado'
				: voucher.estado_pago === 'parcial'
					? 'Parcial'
					: 'Pendiente',
		hash_cpe: voucher.hash_cpe ?? parsedHash,
		resolucion_sunat: 'Representación impresa de Comprobante de Pago Electrónico'
	};
}
