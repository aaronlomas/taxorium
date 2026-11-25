import type { PaperKind } from './logoLayout';
import type { CompanySalesDataLayout, PrintTemplateKind, SalesDataLayout } from './invoiceTypes';

const STORAGE_KEYS: Record<PrintTemplateKind, string> = {
	factura: 'taxorium_sales_data_layout_factura',
	boleta: 'taxorium_sales_data_layout_boleta',
	ticket: 'taxorium_sales_data_layout_ticket'
};

/** Valores estándar de la sección de fecha, DNI, cliente, dirección, etc. */
const DEFAULT_LAYOUTS: Record<PaperKind, SalesDataLayout> = {
	TICKET: {
		size: 11,
		bold: false
	},
	A4: {
		size: 14,
		bold: false
	}
};

export function getSalesDataStorageKey(template: PrintTemplateKind): string {
	return STORAGE_KEYS[template];
}

export function getSalesDataDefaults(paper: PaperKind): SalesDataLayout {
	return DEFAULT_LAYOUTS[paper];
}

function hasWindow(): boolean {
	return typeof window !== 'undefined';
}

function positiveNumber(value: unknown): number | undefined {
	const number = Number(value);
	return Number.isFinite(number) && number > 0 ? number : undefined;
}

function normalizeLayout(value: unknown): CompanySalesDataLayout | undefined {
	if (!value || typeof value !== 'object') return undefined;

	const raw = value as Record<string, unknown>;
	const layout: CompanySalesDataLayout = {};

	const size = positiveNumber(raw.size);
	if (size !== undefined) layout.size = size;
	if (typeof raw.bold === 'boolean') layout.bold = raw.bold;

	return Object.keys(layout).length > 0 ? layout : undefined;
}

function hasLayoutValues(layout?: CompanySalesDataLayout): boolean {
	return Boolean(layout?.size || layout?.bold !== undefined);
}

export function readStoredSalesDataLayout(
	template: PrintTemplateKind
): CompanySalesDataLayout | undefined {
	if (!hasWindow()) return undefined;

	try {
		const raw = window.localStorage.getItem(STORAGE_KEYS[template]);
		return raw ? normalizeLayout(JSON.parse(raw)) : undefined;
	} catch {
		return undefined;
	}
}

export function saveStoredSalesDataLayout(
	template: PrintTemplateKind,
	layout: CompanySalesDataLayout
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
export function resolveSalesDataLayout(
	template: PrintTemplateKind,
	paper: PaperKind,
	fromData?: CompanySalesDataLayout
): SalesDataLayout {
	const base = getSalesDataDefaults(paper);
	const source = hasLayoutValues(fromData) ? fromData : readStoredSalesDataLayout(template);

	return {
		size: positiveNumber(source?.size) ?? base.size,
		bold: source?.bold ?? base.bold
	};
}
