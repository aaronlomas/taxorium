import type { PaperKind } from './logoLayout';
import type {
	CompanyTextHeaderLayout,
	LogoPosition,
	PrintTemplateKind,
	TextHeaderLayout
} from './invoiceTypes';

const STORAGE_KEYS: Record<PrintTemplateKind, string> = {
	factura: 'taxorium_text_header_layout_factura',
	boleta: 'taxorium_text_header_layout_boleta',
	ticket: 'taxorium_text_header_layout_ticket'
};

/**
 * Valores estándar por papel y posición del logo. Corresponden a las clases
 * tipográficas que tenía el template antes de hacer configurable el encabezado.
 */
const DEFAULT_LAYOUTS: Record<PaperKind, Record<LogoPosition, TextHeaderLayout>> = {
	TICKET: {
		top: {
			titleSize: 14,
			titleSpacing: 0,
			addressSize: 12,
			addressBold: false,
			rucSize: 12,
			rucBold: true,
			phoneSize: 12,
			phoneBold: false
		},
		left: {
			titleSize: 12,
			titleSpacing: 0,
			addressSize: 11,
			addressBold: false,
			rucSize: 11,
			rucBold: true,
			phoneSize: 11,
			phoneBold: false
		},
		banner: {
			titleSize: 14,
			titleSpacing: 0,
			addressSize: 12,
			addressBold: false,
			rucSize: 12,
			rucBold: true,
			phoneSize: 12,
			phoneBold: false
		}
	},
	A4: {
		top: {
			titleSize: 20,
			titleSpacing: 0,
			addressSize: 14,
			addressBold: false,
			rucSize: 18,
			rucBold: true,
			phoneSize: 14,
			phoneBold: false
		},
		left: {
			titleSize: 20,
			titleSpacing: 0,
			addressSize: 14,
			addressBold: false,
			rucSize: 18,
			rucBold: true,
			phoneSize: 14,
			phoneBold: false
		},
		banner: {
			titleSize: 20,
			titleSpacing: 0,
			addressSize: 14,
			addressBold: false,
			rucSize: 18,
			rucBold: true,
			phoneSize: 14,
			phoneBold: false
		}
	}
};

export function getTextHeaderStorageKey(template: PrintTemplateKind): string {
	return STORAGE_KEYS[template];
}

export function getTextHeaderDefaults(paper: PaperKind, position: LogoPosition): TextHeaderLayout {
	return DEFAULT_LAYOUTS[paper][position];
}

function hasWindow(): boolean {
	return typeof window !== 'undefined';
}

function positiveNumber(value: unknown): number | undefined {
	const number = Number(value);
	return Number.isFinite(number) && number > 0 ? number : undefined;
}

/** El letter-spacing puede ser 0 o negativo, así que no se filtra por > 0. */
function spacingNumber(value: unknown): number | undefined {
	const number = Number(value);
	return Number.isFinite(number) ? number : undefined;
}

function normalizeLayout(value: unknown): CompanyTextHeaderLayout | undefined {
	if (!value || typeof value !== 'object') return undefined;

	const raw = value as Record<string, unknown>;
	const layout: CompanyTextHeaderLayout = {};

	const titleSize = positiveNumber(raw.titleSize);
	if (titleSize !== undefined) layout.titleSize = titleSize;
	const titleSpacing = spacingNumber(raw.titleSpacing);
	if (titleSpacing !== undefined) layout.titleSpacing = titleSpacing;

	const addressSize = positiveNumber(raw.addressSize);
	if (addressSize !== undefined) layout.addressSize = addressSize;
	if (typeof raw.addressBold === 'boolean') layout.addressBold = raw.addressBold;

	const rucSize = positiveNumber(raw.rucSize);
	if (rucSize !== undefined) layout.rucSize = rucSize;
	if (typeof raw.rucBold === 'boolean') layout.rucBold = raw.rucBold;

	const phoneSize = positiveNumber(raw.phoneSize);
	if (phoneSize !== undefined) layout.phoneSize = phoneSize;
	if (typeof raw.phoneBold === 'boolean') layout.phoneBold = raw.phoneBold;

	return Object.keys(layout).length > 0 ? layout : undefined;
}

function hasLayoutValues(layout?: CompanyTextHeaderLayout): boolean {
	return Boolean(
		layout?.titleSize ||
		layout?.titleSpacing === 0 ||
		layout?.titleSpacing ||
		layout?.addressSize ||
		layout?.addressBold !== undefined ||
		layout?.rucSize ||
		layout?.rucBold !== undefined ||
		layout?.phoneSize ||
		layout?.phoneBold !== undefined
	);
}

export function readStoredTextHeaderLayout(
	template: PrintTemplateKind
): CompanyTextHeaderLayout | undefined {
	if (!hasWindow()) return undefined;

	try {
		const raw = window.localStorage.getItem(STORAGE_KEYS[template]);
		return raw ? normalizeLayout(JSON.parse(raw)) : undefined;
	} catch {
		return undefined;
	}
}

export function saveStoredTextHeaderLayout(
	template: PrintTemplateKind,
	layout: CompanyTextHeaderLayout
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
export function resolveTextHeaderLayout(
	template: PrintTemplateKind,
	paper: PaperKind,
	position: LogoPosition,
	fromData?: CompanyTextHeaderLayout
): TextHeaderLayout {
	const base = getTextHeaderDefaults(paper, position);
	const source = hasLayoutValues(fromData) ? fromData : readStoredTextHeaderLayout(template);

	return {
		titleSize: positiveNumber(source?.titleSize) ?? base.titleSize,
		titleSpacing: spacingNumber(source?.titleSpacing) ?? base.titleSpacing,
		addressSize: positiveNumber(source?.addressSize) ?? base.addressSize,
		addressBold: source?.addressBold ?? base.addressBold,
		rucSize: positiveNumber(source?.rucSize) ?? base.rucSize,
		rucBold: source?.rucBold ?? base.rucBold,
		phoneSize: positiveNumber(source?.phoneSize) ?? base.phoneSize,
		phoneBold: source?.phoneBold ?? base.phoneBold
	};
}
