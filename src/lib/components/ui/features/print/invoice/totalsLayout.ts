import type { PaperKind } from './logoLayout';
import type { CompanyTotalsLayout, PrintTemplateKind, TotalsLayout } from './invoiceTypes';

export type TotalsSectionKey =
	| 'subtotal'
	| 'descuento'
	| 'gratuito'
	| 'inafecto'
	| 'gravado'
	| 'exonerado'
	| 'igv'
	| 'total'
	| 'icbper';

const SECTION_KEYS: readonly TotalsSectionKey[] = [
	'subtotal',
	'descuento',
	'gratuito',
	'inafecto',
	'gravado',
	'exonerado',
	'igv',
	'total',
	'icbper'
];

const STORAGE_KEYS: Record<PrintTemplateKind, string> = {
	factura: 'taxorium_totals_layout_factura',
	boleta: 'taxorium_totals_layout_boleta',
	ticket: 'taxorium_totals_layout_ticket'
};

/** Valores estándar que conservan el aspecto original de cada papel. */
const DEFAULT_LAYOUTS: Record<PaperKind, TotalsLayout> = {
	TICKET: {
		subtotalSize: 12,
		subtotalBold: true,
		descuentoSize: 12,
		descuentoBold: false,
		gratuitoSize: 12,
		gratuitoBold: false,
		inafectoSize: 12,
		inafectoBold: false,
		gravadoSize: 12,
		gravadoBold: false,
		exoneradoSize: 12,
		exoneradoBold: false,
		igvSize: 12,
		igvBold: false,
		totalSize: 12,
		totalBold: true,
		icbperSize: 12,
		icbperBold: false
	},
	A4: {
		subtotalSize: 14,
		subtotalBold: false,
		descuentoSize: 14,
		descuentoBold: false,
		gratuitoSize: 14,
		gratuitoBold: false,
		inafectoSize: 14,
		inafectoBold: false,
		gravadoSize: 14,
		gravadoBold: false,
		exoneradoSize: 14,
		exoneradoBold: false,
		igvSize: 14,
		igvBold: false,
		totalSize: 18,
		totalBold: true,
		icbperSize: 14,
		icbperBold: false
	}
};

export function getTotalsStorageKey(template: PrintTemplateKind): string {
	return STORAGE_KEYS[template];
}

export function getTotalsDefaults(paper: PaperKind): TotalsLayout {
	return DEFAULT_LAYOUTS[paper];
}

function hasWindow(): boolean {
	return typeof window !== 'undefined';
}

function positiveNumber(value: unknown): number | undefined {
	const number = Number(value);
	return Number.isFinite(number) && number > 0 ? number : undefined;
}

function normalizeLayout(value: unknown): CompanyTotalsLayout | undefined {
	if (!value || typeof value !== 'object') return undefined;

	const raw = value as Record<string, unknown>;
	const layout: CompanyTotalsLayout = {};

	for (const key of SECTION_KEYS) {
		const size = positiveNumber(raw[`${key}Size`]);
		if (size !== undefined) layout[`${key}Size`] = size;

		const bold = raw[`${key}Bold`];
		if (typeof bold === 'boolean') layout[`${key}Bold`] = bold;
	}

	return Object.keys(layout).length > 0 ? layout : undefined;
}

function hasLayoutValues(layout?: CompanyTotalsLayout): boolean {
	return SECTION_KEYS.some(
		(key) => layout?.[`${key}Size`] !== undefined || layout?.[`${key}Bold`] !== undefined
	);
}

export function readStoredTotalsLayout(
	template: PrintTemplateKind
): CompanyTotalsLayout | undefined {
	if (!hasWindow()) return undefined;

	try {
		const raw = window.localStorage.getItem(STORAGE_KEYS[template]);
		return raw ? normalizeLayout(JSON.parse(raw)) : undefined;
	} catch {
		return undefined;
	}
}

export function saveStoredTotalsLayout(
	template: PrintTemplateKind,
	layout: CompanyTotalsLayout
): void {
	if (!hasWindow()) return;

	try {
		window.localStorage.setItem(
			STORAGE_KEYS[template],
			JSON.stringify(normalizeLayout(layout) ?? {})
		);
	} catch {
		// Ignorar error de persistencia.
	}
}

/** Resuelve la configuración efectiva: datos del comprobante, storage y estándar. */
export function resolveTotalsLayout(
	template: PrintTemplateKind,
	paper: PaperKind,
	fromData?: CompanyTotalsLayout
): TotalsLayout {
	const base = getTotalsDefaults(paper);
	const source = hasLayoutValues(fromData) ? fromData : readStoredTotalsLayout(template);
	const resolved = { ...base };

	for (const key of SECTION_KEYS) {
		resolved[`${key}Size`] = positiveNumber(source?.[`${key}Size`]) ?? base[`${key}Size`];
		resolved[`${key}Bold`] = source?.[`${key}Bold`] ?? base[`${key}Bold`];
	}

	return resolved;
}
