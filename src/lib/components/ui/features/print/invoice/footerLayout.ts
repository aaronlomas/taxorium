import type { PaperKind } from './logoLayout';
import type {
	CompanyFooterLayout,
	FooterLayout,
	PrintTemplateKind,
	QrPosition
} from './invoiceTypes';

const STORAGE_KEYS: Record<PrintTemplateKind, string> = {
	factura: 'taxorium_footer_layout_factura',
	boleta: 'taxorium_footer_layout_boleta',
	ticket: 'taxorium_footer_layout_ticket'
};

const QR_POSITIONS: QrPosition[] = ['left', 'center', 'right'];

/** Valores estándar del pie: equivalen al ticket antes de hacerlo configurable. */
const DEFAULT_LAYOUTS: Record<PaperKind, FooterLayout> = {
	TICKET: {
		amountSize: 12,
		amountBold: false,
		qrPosition: 'center',
		qrSize: 128
	},
	A4: {
		amountSize: 14,
		amountBold: false,
		qrPosition: 'center',
		qrSize: 112
	}
};

export function getFooterStorageKey(template: PrintTemplateKind): string {
	return STORAGE_KEYS[template];
}

export function getFooterDefaults(paper: PaperKind): FooterLayout {
	return DEFAULT_LAYOUTS[paper];
}

function hasWindow(): boolean {
	return typeof window !== 'undefined';
}

function positiveNumber(value: unknown): number | undefined {
	const number = Number(value);
	return Number.isFinite(number) && number > 0 ? number : undefined;
}

function normalizeLayout(value: unknown): CompanyFooterLayout | undefined {
	if (!value || typeof value !== 'object') return undefined;

	const raw = value as Record<string, unknown>;
	const layout: CompanyFooterLayout = {};

	const amountSize = positiveNumber(raw.amountSize);
	if (amountSize !== undefined) layout.amountSize = amountSize;
	if (typeof raw.amountBold === 'boolean') layout.amountBold = raw.amountBold;

	if (QR_POSITIONS.includes(raw.qrPosition as QrPosition))
		layout.qrPosition = raw.qrPosition as QrPosition;

	const qrSize = positiveNumber(raw.qrSize);
	if (qrSize !== undefined) layout.qrSize = qrSize;

	return Object.keys(layout).length > 0 ? layout : undefined;
}

function hasLayoutValues(layout?: CompanyFooterLayout): boolean {
	return Boolean(
		layout?.amountSize || layout?.amountBold !== undefined || layout?.qrPosition || layout?.qrSize
	);
}

export function readStoredFooterLayout(
	template: PrintTemplateKind
): CompanyFooterLayout | undefined {
	if (!hasWindow()) return undefined;

	try {
		const raw = window.localStorage.getItem(STORAGE_KEYS[template]);
		return raw ? normalizeLayout(JSON.parse(raw)) : undefined;
	} catch {
		return undefined;
	}
}

export function saveStoredFooterLayout(
	template: PrintTemplateKind,
	layout: CompanyFooterLayout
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
export function resolveFooterLayout(
	template: PrintTemplateKind,
	paper: PaperKind,
	fromData?: CompanyFooterLayout
): FooterLayout {
	const base = getFooterDefaults(paper);
	const source = hasLayoutValues(fromData) ? fromData : readStoredFooterLayout(template);

	return {
		amountSize: positiveNumber(source?.amountSize) ?? base.amountSize,
		amountBold: source?.amountBold ?? base.amountBold,
		qrPosition: source?.qrPosition ?? base.qrPosition,
		qrSize: positiveNumber(source?.qrSize) ?? base.qrSize
	};
}
