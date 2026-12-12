import type { PrintableInvoiceData } from './invoiceTypes';
import { toIsoFecha } from '../../vouchers/state/voucherContext';

/**
 * Datos que exige SUNAT para el código QR de un comprobante electrónico.
 * El orden de los campos es fijo y se separan con una barra vertical (`|`).
 */
export interface SunatQrInput {
	/** RUC del emisor (11 dígitos). */
	rucEmisor: string;
	/** Código SUNAT de dos dígitos: 01, 03, 07 u 08. */
	tipoComprobante: string;
	/** Serie del comprobante, p. ej. `F001`. */
	serie: string;
	/** Correlativo del comprobante, p. ej. `00000123`. */
	numero: string;
	/** Importe total del IGV; `0.00` cuando la operación es exonerada o inafecta. */
	totalIgv: number;
	/** Importe total cobrado en el comprobante. */
	totalVenta: number;
	/** Fecha de emisión en formato `YYYY-MM-DD`. */
	fechaEmision: string;
	/** Código SUNAT del tipo de documento del adquirente (catálogo 06). */
	tipoDocAdquirente: string;
	/** Número de documento del adquirente; vacío cuando el tipo es `0`. */
	numDocAdquirente: string;
	/** Hash de la firma digital (DigestValue). Se usan los primeros 28 caracteres. */
	hashFirma: string;
}

/** Normaliza texto para comparar etiquetas sin tildes ni mayúsculas. */
function normalizar(value: string): string {
	return value
		.trim()
		.normalize('NFD')
		.replace(/[\u0300-\u036f]/g, '')
		.replace(/\s+/g, ' ')
		.toUpperCase();
}

/** Elimina el separador de campos para no romper la cadena del QR. */
function limpiar(value: string | undefined | null): string {
	return (value ?? '').replace(/\|/g, '').trim();
}

function monto(value: number | undefined): string {
	return (Number.isFinite(value) ? (value as number) : 0).toFixed(2);
}

/**
 * Código SUNAT (catálogo 01) a partir de la etiqueta del comprobante o del
 * propio código. Las notas se evalúan primero porque sus series empiezan con
 * `F` o `B` igual que las facturas y boletas.
 */
export function tipoComprobanteCodigo(tipoComprobante: string, serie = ''): string {
	const valor = normalizar(tipoComprobante);

	if (valor.includes('NOTA DE CREDITO')) return '07';
	if (valor.includes('NOTA DE DEBITO')) return '08';
	if (valor.includes('FACTURA')) return '01';
	if (valor.includes('BOLETA')) return '03';

	const codigo = valor.match(/^(0[1-9]|1[0-9]|20)$/)?.[1];
	if (codigo) return codigo;

	const prefijo = normalizar(serie);
	if (prefijo.startsWith('FC') || prefijo.startsWith('BC')) return '07';
	if (prefijo.startsWith('FD') || prefijo.startsWith('BD')) return '08';
	if (prefijo.startsWith('F')) return '01';
	if (prefijo.startsWith('B')) return '03';

	return '';
}

/**
 * Código SUNAT (catálogo 06) del tipo de documento del adquirente.
 * `RUC Ext.` debe evaluarse antes que `RUC` para no confundirlos.
 */
export function tipoDocumentoAdquirenteCodigo(tipoDocumento: string): string {
	const valor = normalizar(tipoDocumento);

	// El cliente genérico se guarda con '-' y viaja como catálogo 06 = '0'.
	if (valor === '-' || valor === '0' || valor.includes('varios') || valor === 'sin documento') {
		return '0';
	}
	if (/^[01467]$/.test(valor)) return valor;
	if (valor === 'CE' || valor === 'C.E.' || valor === 'CARNET') return '4';
	if (valor.includes('RUC EXT')) return '4';
	if (valor.includes('CARNE') || valor.includes('EXTRANJER')) return '4';
	if (valor.includes('PASAPORTE')) return '7';
	if (valor.includes('RUC')) return '6';
	if (valor.includes('DNI')) return '1';

	return '1';
}

/** Separa `F001-00000123` en serie y correlativo. */
function partirSerieCorrelativo(serieCorrelativo: string): { serie: string; numero: string } {
	const valor = limpiar(serieCorrelativo);
	const separador = valor.indexOf('-');

	if (separador === -1) {
		return { serie: valor, numero: '' };
	}

	return {
		serie: valor.slice(0, separador).trim(),
		numero: valor.slice(separador + 1).trim()
	};
}

/** Arma la cadena exacta del QR según la estructura definida para SUNAT. */
export function buildSunatQrString(input: SunatQrInput): string {
	return [
		limpiar(input.rucEmisor),
		limpiar(input.tipoComprobante),
		limpiar(input.serie),
		limpiar(input.numero),
		monto(input.totalIgv),
		monto(input.totalVenta),
		toIsoFecha(input.fechaEmision),
		limpiar(input.tipoDocAdquirente),
		limpiar(input.numDocAdquirente),
		limpiar(input.hashFirma).slice(0, 28)
	].join('|');
}

/**
 * Construye la cadena del QR a partir de los datos que ya usa la plantilla de
 * impresión, aplicando las reglas de `tasks.md`:
 * `RUC | Tipo | Serie | Número | IGV | Total | Fecha | TipoDoc | NumDoc | Hash`.
 */
export function buildInvoiceQrString(data: PrintableInvoiceData): string {
	const { serie, numero } = partirSerieCorrelativo(data.serie_correlativo);
	const numeroDoc = limpiar(data.cliente.num_doc);
	const sinDocumento = numeroDoc === '' || numeroDoc === '-' || /^0+$/.test(numeroDoc);
	const tipoDoc = tipoDocumentoAdquirenteCodigo(data.cliente.tipo_doc);

	return buildSunatQrString({
		rucEmisor: data.empresa.ruc,
		tipoComprobante: tipoComprobanteCodigo(data.tipo_comprobante, serie),
		serie,
		numero,
		totalIgv: data.totales.igv,
		totalVenta: data.totales.total,
		fechaEmision: data.fecha_emision,
		tipoDocAdquirente: sinDocumento ? '0' : tipoDoc,
		numDocAdquirente: sinDocumento ? '' : numeroDoc,
		hashFirma: data.hash_cpe ?? ''
	});
}

/**
 * Extrae el `DigestValue` del XML firmado. Sirve como respaldo cuando el
 * comprobante no tiene `hash_cpe` guardado en la base de datos.
 */
export function extractDigestValue(xml: string): string {
	const match = xml.match(/<(?:\w+:)?DigestValue[^>]*>\s*([^<]+?)\s*<\/(?:\w+:)?DigestValue>/);
	return match?.[1]?.trim() ?? '';
}
