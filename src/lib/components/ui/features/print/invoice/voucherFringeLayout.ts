import type { PaperKind } from './logoLayout';
import type {
	CompanyVoucherFringeLayout,
	PrintTemplateKind,
	VoucherFringeLayout
} from './invoiceTypes';

const STORAGE_KEYS: Record<PrintTemplateKind, string> = {
	factura: 'taxorium_voucher_fringe_layout_factura',
	boleta: 'taxorium_voucher_fringe_layout_boleta',
	ticket: 'taxorium_voucher_fringe_layout_ticket'
};

/** Valores estándar que tenían el nombre y el correlativo antes de ser configurables. */
const DEFAULT_LAYOUTS: Record<PaperKind, VoucherFringeLayout> = {
	TICKET: {
		tipoSize: 12,
		tipoBold: false,
		serieSize: 16,
		serieBold: true
	},
	A4: {
		tipoSize: 18,
		tipoBold: true,
		serieSize: 20,
		serieBold: true
	}
};

export function getVoucherFringeStorageKey(template: PrintTemplateKind): string {
	return STORAGE_KEYS[template];
}

export function getVoucherFringeDefaults(paper: PaperKind): VoucherFringeLayout {
	return DEFAULT_LAYOUTS[paper];
}

function hasWindow(): boolean {
	return typeof window !== 'undefined';
}

function positiveNumber(value: unknown): number | undefined {
	const number = Number(value);
	return Number.isFinite(number) && number > 0 ? number : undefined;
}

function normalizeLayout(value: unknown): CompanyVoucherFringeLayout | undefined {
	if (!value || typeof value !== 'object') return undefined;

	const raw = value as Record<string, unknown>;
	const layout: CompanyVoucherFringeLayout = {};

	const tipoSize = positiveNumber(raw.tipoSize);
	if (tipoSize !== undefined) layout.tipoSize = tipoSize;
	if (typeof raw.tipoBold === 'boolean') layout.tipoBold = raw.tipoBold;

	const serieSize = positiveNumber(raw.serieSize);
	if (serieSize !== undefined) layout.serieSize = serieSize;
	if (typeof raw.serieBold === 'boolean') layout.serieBold = raw.serieBold;

	return Object.keys(layout).length > 0 ? layout : undefined;
}

function hasLayoutValues(layout?: CompanyVoucherFringeLayout): boolean {
	return Boolean(
		layout?.tipoSize ||
		layout?.tipoBold !== undefined ||
		layout?.serieSize ||
		layout?.serieBold !== undefined
	);
}

export function readStoredVoucherFringeLayout(
	template: PrintTemplateKind
): CompanyVoucherFringeLayout | undefined {
	if (!hasWindow()) return undefined;

	try {
		const raw = window.localStorage.getItem(STORAGE_KEYS[template]);
		return raw ? normalizeLayout(JSON.parse(raw)) : undefined;
	} catch {
		return undefined;
	}
}

export function saveStoredVoucherFringeLayout(
	template: PrintTemplateKind,
	layout: CompanyVoucherFringeLayout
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
export function resolveVoucherFringeLayout(
	template: PrintTemplateKind,
	paper: PaperKind,
	fromData?: CompanyVoucherFringeLayout
): VoucherFringeLayout {
	const base = getVoucherFringeDefaults(paper);
	const source = hasLayoutValues(fromData) ? fromData : readStoredVoucherFringeLayout(template);

	return {
		tipoSize: positiveNumber(source?.tipoSize) ?? base.tipoSize,
		tipoBold: source?.tipoBold ?? base.tipoBold,
		serieSize: positiveNumber(source?.serieSize) ?? base.serieSize,
		serieBold: source?.serieBold ?? base.serieBold
	};
}
