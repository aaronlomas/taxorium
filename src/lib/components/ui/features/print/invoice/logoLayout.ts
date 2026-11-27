import type {
	CompanyLogoLayout,
	LogoAlignX,
	LogoAlignY,
	LogoFit,
	LogoLayout,
	LogoPosition,
	LogoShape,
	LogoSize,
	PrintableInvoiceData,
	PrintTemplateKind
} from './invoiceTypes';

/** Clave compartida que se usaba antes de separar la configuración por plantilla. */
const LEGACY_STORAGE_KEY = 'taxorium_ticket_logo_layout';

const STORAGE_KEYS: Record<PrintTemplateKind, string> = {
	factura: 'taxorium_logo_layout_factura',
	boleta: 'taxorium_logo_layout_boleta',
	ticket: 'taxorium_logo_layout_ticket'
};

const POSITIONS: LogoPosition[] = ['top', 'left', 'banner'];
const SHAPES: LogoShape[] = ['circle', 'square', 'rounded'];
const SIZES: LogoSize[] = ['sm', 'md', 'lg'];
const FITS: LogoFit[] = ['cover', 'fill'];
const ALIGN_X_VALUES: LogoAlignX[] = ['left', 'center', 'right'];
const ALIGN_Y_VALUES: LogoAlignY[] = ['top', 'center', 'bottom'];

export const DEFAULT_LOGO_LAYOUT: LogoLayout = {
	position: 'top',
	shape: 'circle',
	size: 'md',
	fit: 'cover',
	alignX: 'center',
	alignY: 'center',
	bordered: true
};

export interface LogoDimensions {
	width: number;
	height: number;
}

export type PaperKind = 'TICKET' | 'A4';

/**
 * Tamaños estándar de P/M/G medidos sobre el área visible del logo
 * (el contenedor suma 1px de borde por lado, que no cuenta aquí).
 */
const PRESET_DIMENSIONS: Record<
	PaperKind,
	Record<LogoPosition, Record<LogoSize, LogoDimensions>>
> = {
	TICKET: {
		top: {
			sm: { width: 54, height: 54 },
			md: { width: 70, height: 70 },
			lg: { width: 94, height: 94 }
		},
		left: {
			sm: { width: 54, height: 54 },
			md: { width: 62, height: 62 },
			lg: { width: 78, height: 78 }
		},
		banner: {
			sm: { width: 46, height: 46 },
			md: { width: 62, height: 62 },
			lg: { width: 78, height: 78 }
		}
	},
	A4: {
		top: {
			sm: { width: 62, height: 62 },
			md: { width: 94, height: 94 },
			lg: { width: 126, height: 126 }
		},
		left: {
			sm: { width: 54, height: 54 },
			md: { width: 70, height: 70 },
			lg: { width: 94, height: 94 }
		},
		banner: {
			sm: { width: 62, height: 62 },
			md: { width: 94, height: 94 },
			lg: { width: 126, height: 126 }
		}
	}
};

export function getPaperKindForTemplate(template: PrintTemplateKind): PaperKind {
	return template === 'ticket' ? 'TICKET' : 'A4';
}

export function getPresetLogoDimensions(
	paper: PaperKind,
	position: LogoPosition,
	size: LogoSize
): LogoDimensions {
	return PRESET_DIMENSIONS[paper][position][size];
}

/** Atajo para resolver el papel a partir de la plantilla que se está editando. */
export function getPresetDimensionsForTemplate(
	template: PrintTemplateKind,
	position: LogoPosition,
	size: LogoSize
): LogoDimensions {
	return getPresetLogoDimensions(getPaperKindForTemplate(template), position, size);
}

/**
 * Dimensiones finales: el valor personalizado manda; si no hay uno válido,
 * se usa el tamaño estándar P/M/G correspondiente a la plantilla y posición.
 */
export function getEffectiveLogoDimensions(
	template: PrintTemplateKind,
	position: LogoPosition,
	size: LogoSize,
	custom?: { width?: number; height?: number }
): LogoDimensions {
	const preset = getPresetDimensionsForTemplate(template, position, size);
	const width = Number(custom?.width);
	const height = Number(custom?.height);

	return {
		width: Number.isFinite(width) && width > 0 ? width : preset.width,
		height: Number.isFinite(height) && height > 0 ? height : preset.height
	};
}

function hasWindow(): boolean {
	return typeof window !== 'undefined';
}

/** Filtra valores inválidos para no propagar configuraciones corruptas al template. */
function normalizeLayout(value: unknown): CompanyLogoLayout | undefined {
	if (!value || typeof value !== 'object') return undefined;

	const raw = value as Record<string, unknown>;
	const layout: CompanyLogoLayout = {};

	if (POSITIONS.includes(raw.position as LogoPosition))
		layout.position = raw.position as LogoPosition;
	if (SHAPES.includes(raw.shape as LogoShape)) layout.shape = raw.shape as LogoShape;
	if (SIZES.includes(raw.size as LogoSize)) layout.size = raw.size as LogoSize;
	if (FITS.includes(raw.fit as LogoFit)) layout.fit = raw.fit as LogoFit;
	if (ALIGN_X_VALUES.includes(raw.alignX as LogoAlignX)) layout.alignX = raw.alignX as LogoAlignX;
	if (ALIGN_Y_VALUES.includes(raw.alignY as LogoAlignY)) layout.alignY = raw.alignY as LogoAlignY;
	if (typeof raw.bordered === 'boolean') layout.bordered = raw.bordered;

	const width = Number(raw.width);
	if (Number.isFinite(width) && width > 0) layout.width = width;
	const height = Number(raw.height);
	if (Number.isFinite(height) && height > 0) layout.height = height;
	const x = Number(raw.x);
	if (Number.isFinite(x)) layout.x = x;
	const y = Number(raw.y);
	if (Number.isFinite(y)) layout.y = y;

	return Object.keys(layout).length > 0 ? layout : undefined;
}

function hasLayoutValues(layout?: CompanyLogoLayout): boolean {
	return Boolean(
		layout?.position ||
		layout?.shape ||
		layout?.size ||
		layout?.fit ||
		layout?.alignX ||
		layout?.alignY ||
		typeof layout?.bordered === 'boolean' ||
		layout?.width ||
		layout?.height ||
		layout?.x ||
		layout?.y
	);
}

export function getLogoLayoutStorageKey(template: PrintTemplateKind): string {
	return STORAGE_KEYS[template];
}

/** Lee únicamente la configuración guardada para la plantilla indicada. */
export function readStoredLogoLayout(template: PrintTemplateKind): CompanyLogoLayout | undefined {
	if (!hasWindow()) return undefined;

	try {
		const raw = window.localStorage.getItem(STORAGE_KEYS[template]);
		if (raw) return normalizeLayout(JSON.parse(raw));

		// Migración única: el layout compartido anterior ahora pertenece al ticket.
		if (template === 'ticket') {
			const legacyRaw = window.localStorage.getItem(LEGACY_STORAGE_KEY);
			if (legacyRaw) {
				const legacyLayout = normalizeLayout(JSON.parse(legacyRaw));
				if (legacyLayout) {
					window.localStorage.setItem(STORAGE_KEYS.ticket, JSON.stringify(legacyLayout));
				}
				window.localStorage.removeItem(LEGACY_STORAGE_KEY);
				return legacyLayout;
			}
		}
	} catch {
		// Ignorar almacenamiento no disponible o datos corruptos.
	}

	return undefined;
}

/** Guarda la configuración de una plantilla sin tocar las demás. */
export function saveStoredLogoLayout(template: PrintTemplateKind, layout: CompanyLogoLayout): void {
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

/** Devuelve la configuración efectiva de una plantilla, con valores por defecto. */
export function resolveLogoLayout(
	template: PrintTemplateKind,
	fromData?: CompanyLogoLayout
): LogoLayout {
	const source = hasLayoutValues(fromData) ? fromData : readStoredLogoLayout(template);

	return {
		position: source?.position ?? DEFAULT_LOGO_LAYOUT.position,
		shape: source?.shape ?? DEFAULT_LOGO_LAYOUT.shape,
		size: source?.size ?? DEFAULT_LOGO_LAYOUT.size,
		fit: source?.fit ?? DEFAULT_LOGO_LAYOUT.fit,
		alignX: source?.alignX ?? DEFAULT_LOGO_LAYOUT.alignX,
		alignY: source?.alignY ?? DEFAULT_LOGO_LAYOUT.alignY,
		bordered: source?.bordered ?? DEFAULT_LOGO_LAYOUT.bordered,
		width: source?.width,
		height: source?.height,
		x: source?.x,
		y: source?.y
	};
}

/** Determina la plantilla en función del comprobante y del papel elegido. */
export function getTemplateKindForVoucher(
	numeroComprobante: string,
	paperFormat: 'a4' | 'ticket80mm'
): PrintTemplateKind {
	if (paperFormat === 'ticket80mm') return 'ticket';
	return numeroComprobante.toUpperCase().startsWith('F') ? 'factura' : 'boleta';
}

/** Determina la plantilla cuando solo se dispone de los datos ya armados para imprimir. */
export function getTemplateKindFromPrintable(
	data: Pick<PrintableInvoiceData, 'formato' | 'serie_correlativo'>
): PrintTemplateKind {
	if (data.formato === 'TICKET') return 'ticket';
	return data.serie_correlativo?.toUpperCase().startsWith('F') ? 'factura' : 'boleta';
}
