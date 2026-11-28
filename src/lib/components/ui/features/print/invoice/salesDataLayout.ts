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
		bold: false,
		observacionesTitleSize: 11,
		observacionesTitleBold: false,
		observacionesContentSize: 11,
		observacionesContentBold: false
	},
	A4: {
		size: 14,
		bold: false,
		observacionesTitleSize: 14,
		observacionesTitleBold: false,
		observacionesContentSize: 14,
		observacionesContentBold: false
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

	const titleSize = positiveNumber(raw.observacionesTitleSize);
	if (titleSize !== undefined) layout.observacionesTitleSize = titleSize;
	if (typeof raw.observacionesTitleBold === 'boolean') {
		layout.observacionesTitleBold = raw.observacionesTitleBold;
	}

	const contentSize = positiveNumber(raw.observacionesContentSize);
	if (contentSize !== undefined) layout.observacionesContentSize = contentSize;
	if (typeof raw.observacionesContentBold === 'boolean') {
		layout.observacionesContentBold = raw.observacionesContentBold;
	}

	return Object.keys(layout).length > 0 ? layout : undefined;
}

function hasLayoutValues(layout?: CompanySalesDataLayout): boolean {
	return Boolean(
		layout?.size ||
		layout?.bold !== undefined ||
		layout?.observacionesTitleSize ||
		layout?.observacionesTitleBold !== undefined ||
		layout?.observacionesContentSize ||
		layout?.observacionesContentBold !== undefined
	);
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
		bold: source?.bold ?? base.bold,
		observacionesTitleSize:
			positiveNumber(source?.observacionesTitleSize) ?? base.observacionesTitleSize,
		observacionesTitleBold: source?.observacionesTitleBold ?? base.observacionesTitleBold,
		observacionesContentSize:
			positiveNumber(source?.observacionesContentSize) ?? base.observacionesContentSize,
		observacionesContentBold: source?.observacionesContentBold ?? base.observacionesContentBold
	};
}
