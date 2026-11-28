import type { PaperKind } from './logoLayout';
import type {
	CompanySalesDetailsLayout,
	PrintTemplateKind,
	SalesDetailsLayout
} from './invoiceTypes';

export type SalesDetailsSectionKey = 'columns' | 'content';

const SECTION_KEYS: readonly SalesDetailsSectionKey[] = ['columns', 'content'];

const STORAGE_KEYS: Record<PrintTemplateKind, string> = {
	factura: 'taxorium_sales_details_layout_factura',
	boleta: 'taxorium_sales_details_layout_boleta',
	ticket: 'taxorium_sales_details_layout_ticket'
};

/** Valores estándar que conservan el aspecto original de cada papel. */
const DEFAULT_LAYOUTS: Record<PaperKind, SalesDetailsLayout> = {
	TICKET: {
		columnsSize: 11,
		columnsBold: true,
		contentSize: 11,
		contentBold: false
	},
	A4: {
		columnsSize: 14,
		columnsBold: true,
		contentSize: 14,
		contentBold: false
	}
};

export function getSalesDetailsStorageKey(template: PrintTemplateKind): string {
	return STORAGE_KEYS[template];
}

export function getSalesDetailsDefaults(paper: PaperKind): SalesDetailsLayout {
	return DEFAULT_LAYOUTS[paper];
}

function hasWindow(): boolean {
	return typeof window !== 'undefined';
}

function positiveNumber(value: unknown): number | undefined {
	const number = Number(value);
	return Number.isFinite(number) && number > 0 ? number : undefined;
}

function normalizeLayout(value: unknown): CompanySalesDetailsLayout | undefined {
	if (!value || typeof value !== 'object') return undefined;

	const raw = value as Record<string, unknown>;
	const layout: CompanySalesDetailsLayout = {};

	for (const key of SECTION_KEYS) {
		const size = positiveNumber(raw[`${key}Size`]);
		if (size !== undefined) layout[`${key}Size`] = size;

		const bold = raw[`${key}Bold`];
		if (typeof bold === 'boolean') layout[`${key}Bold`] = bold;
	}

	return Object.keys(layout).length > 0 ? layout : undefined;
}

function hasLayoutValues(layout?: CompanySalesDetailsLayout): boolean {
	return SECTION_KEYS.some(
		(key) => layout?.[`${key}Size`] !== undefined || layout?.[`${key}Bold`] !== undefined
	);
}

export function readStoredSalesDetailsLayout(
	template: PrintTemplateKind
): CompanySalesDetailsLayout | undefined {
	if (!hasWindow()) return undefined;

	try {
		const raw = window.localStorage.getItem(STORAGE_KEYS[template]);
		return raw ? normalizeLayout(JSON.parse(raw)) : undefined;
	} catch {
		return undefined;
	}
}

export function saveStoredSalesDetailsLayout(
	template: PrintTemplateKind,
	layout: CompanySalesDetailsLayout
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
export function resolveSalesDetailsLayout(
	template: PrintTemplateKind,
	paper: PaperKind,
	fromData?: CompanySalesDetailsLayout
): SalesDetailsLayout {
	const base = getSalesDetailsDefaults(paper);
	const source = hasLayoutValues(fromData) ? fromData : readStoredSalesDetailsLayout(template);
	const resolved = { ...base };

	for (const key of SECTION_KEYS) {
		resolved[`${key}Size`] = positiveNumber(source?.[`${key}Size`]) ?? base[`${key}Size`];
		resolved[`${key}Bold`] = source?.[`${key}Bold`] ?? base[`${key}Bold`];
	}

	return resolved;
}
