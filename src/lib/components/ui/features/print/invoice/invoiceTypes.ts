export type LogoPosition = 'top' | 'left' | 'banner';
export type LogoShape = 'circle' | 'square' | 'rounded';
export type LogoSize = 'sm' | 'md' | 'lg';
export type LogoFit = 'cover' | 'fill';
export type LogoAlignX = 'left' | 'center' | 'right';
export type LogoAlignY = 'top' | 'center' | 'bottom';

/** Plantilla de impresión a la que pertenece una configuración de logo. */
export type PrintTemplateKind = 'factura' | 'boleta' | 'ticket';

/** Configuración resuelta (sin valores opcionales) del logo de una plantilla. */
export interface LogoLayout {
	position: LogoPosition;
	shape: LogoShape;
	size: LogoSize;
	fit: LogoFit;
	alignX: LogoAlignX;
	alignY: LogoAlignY;
	bordered: boolean;
	x?: number;
	y?: number;
	width?: number;
	height?: number;
}

export interface CompanyLogoLayout {
	position?: LogoPosition;
	shape?: LogoShape;
	size?: LogoSize;
	fit?: LogoFit;
	alignX?: LogoAlignX;
	alignY?: LogoAlignY;
	bordered?: boolean;
	x?: number;
	y?: number;
	width?: number;
	height?: number;
}

/** Configuración editable del encabezado de texto (valores ausentes = estándar). */
export interface CompanyTextHeaderLayout {
	/** Tamaño del título de la empresa en px. */
	titleSize?: number;
	/** Letter-spacing del título en px. */
	titleSpacing?: number;
	addressSize?: number;
	addressBold?: boolean;
	rucSize?: number;
	rucBold?: boolean;
	phoneSize?: number;
	phoneBold?: boolean;
}

/** Configuración resuelta del encabezado de texto, sin valores opcionales. */
export interface TextHeaderLayout {
	titleSize: number;
	titleSpacing: number;
	addressSize: number;
	addressBold: boolean;
	rucSize: number;
	rucBold: boolean;
	phoneSize: number;
	phoneBold: boolean;
}

/** Configuración editable de la franja del comprobante (valores ausentes = estándar). */
export interface CompanyVoucherFringeLayout {
	/** Tamaño del nombre del comprobante en px. */
	tipoSize?: number;
	tipoBold?: boolean;
	/** Tamaño de la serie y número correlativo en px. */
	serieSize?: number;
	serieBold?: boolean;
}

/** Configuración resuelta de la franja del comprobante, sin valores opcionales. */
export interface VoucherFringeLayout {
	tipoSize: number;
	tipoBold: boolean;
	serieSize: number;
	serieBold: boolean;
}

/** Configuración editable de los datos de venta (valores ausentes = estándar). */
export interface CompanySalesDataLayout {
	/** Tamaño de la fecha, DNI, cliente, dirección, etc. en px. */
	size?: number;
	bold?: boolean;
	/** Tamaño de la etiqueta "Observaciones" en px. */
	observacionesTitleSize?: number;
	observacionesTitleBold?: boolean;
	/** Tamaño del texto de observaciones (`info_adicional`) en px. */
	observacionesContentSize?: number;
	observacionesContentBold?: boolean;
}

/** Configuración resuelta de los datos de venta, sin valores opcionales. */
export interface SalesDataLayout {
	size: number;
	bold: boolean;
	observacionesTitleSize: number;
	observacionesTitleBold: boolean;
	observacionesContentSize: number;
	observacionesContentBold: boolean;
}

/** Configuración editable del detalle de venta (valores ausentes = estándar). */
export interface CompanySalesDetailsLayout {
	/** Tamaño de la fila de columnas en px. */
	columnsSize?: number;
	columnsBold?: boolean;
	/** Tamaño de las filas de productos en px. */
	contentSize?: number;
	contentBold?: boolean;
}

/** Configuración resuelta del detalle de venta, sin valores opcionales. */
export interface SalesDetailsLayout {
	columnsSize: number;
	columnsBold: boolean;
	contentSize: number;
	contentBold: boolean;
}

/** Configuración editable de la tabla de totales (valores ausentes = estándar). */
export interface CompanyTotalsLayout {
	subtotalSize?: number;
	subtotalBold?: boolean;
	descuentoSize?: number;
	descuentoBold?: boolean;
	gratuitoSize?: number;
	gratuitoBold?: boolean;
	inafectoSize?: number;
	inafectoBold?: boolean;
	gravadoSize?: number;
	gravadoBold?: boolean;
	exoneradoSize?: number;
	exoneradoBold?: boolean;
	igvSize?: number;
	igvBold?: boolean;
	/** Importe total del comprobante. */
	totalSize?: number;
	totalBold?: boolean;
	icbperSize?: number;
	icbperBold?: boolean;
}

/** Configuración resuelta de la tabla de totales, sin valores opcionales. */
export interface TotalsLayout {
	subtotalSize: number;
	subtotalBold: boolean;
	descuentoSize: number;
	descuentoBold: boolean;
	gratuitoSize: number;
	gratuitoBold: boolean;
	inafectoSize: number;
	inafectoBold: boolean;
	gravadoSize: number;
	gravadoBold: boolean;
	exoneradoSize: number;
	exoneradoBold: boolean;
	igvSize: number;
	igvBold: boolean;
	totalSize: number;
	totalBold: boolean;
	icbperSize: number;
	icbperBold: boolean;
}

/** Alineación horizontal del código QR en el pie del ticket. */
export type QrPosition = 'left' | 'center' | 'right';

/** Configuración editable del pie de comprobante (solo se aplica al ticket). */
export interface CompanyFooterLayout {
	amountSize?: number;
	amountBold?: boolean;
	qrPosition?: QrPosition;
	qrSize?: number;
}

/** Configuración resuelta del pie de comprobante, sin valores opcionales. */
export interface FooterLayout {
	amountSize: number;
	amountBold: boolean;
	qrPosition: QrPosition;
	qrSize: number;
}

export interface PrintCompanyData {
	ruc: string;
	razon_social: string;
	direccion: string;
	/** Sede del emisor mostrada a la izquierda de la dirección, p. ej. '0000 - Oficina Principal'. */
	sede?: string;
	ubigeo: string;
	telefono?: string;
	telefono2?: string;
	email?: string;
	logo_url?: string;
	logo_layout?: CompanyLogoLayout;
	text_header_layout?: CompanyTextHeaderLayout;
	voucher_fringe_layout?: CompanyVoucherFringeLayout;
	sales_data_layout?: CompanySalesDataLayout;
	sales_details_layout?: CompanySalesDetailsLayout;
	totals_layout?: CompanyTotalsLayout;
	footer_layout?: CompanyFooterLayout;
}

export interface PrintCustomerData {
	tipo_doc: string; // Ej: 'DNI', 'RUC'
	num_doc: string;
	nombre_o_razon_social: string;
	direccion?: string;
}

export interface PrintItemData {
	cantidad: number;
	unidad: string; // Ej: 'NIU', 'ZZ'
	descripcion: string;
	precio_unitario: number;
	total: number;
}

export interface PrintTotalsData {
	moneda: string; // Ej: 'PEN', 'USD'
	gravado: number;
	igv: number;
	exonerado?: number;
	inafecto?: number;
	gratuito?: number;
	/** Impuesto a las bolsas plásticas (ICBPER), separado del IGV. */
	icbper?: number;
	descuento?: number;
	total: number;
	total_letras?: string; // Ej: "CIEN Y 00/100 SOLES"
}

export interface RelatedDocumentData {
	tipo: 'Factura' | 'Boleta' | 'Nota de Crédito' | 'Nota de Débito';
	serie: string;
	numero: string;
	motivo?: string;
}

/** Metadato adicional clave-valor para plugins o rubros específicos (ej: Mesa, Mozo, Placa). */
export interface InvoiceMetadataItem {
	label: string;
	value: string;
}

export interface PrintableInvoiceData {
	// Metadatos del comprobante
	formato?: 'A4' | 'TICKET'; // Permite al template saber si debe renderizar estilo ancho o angosto
	tipo_comprobante: string; // 'Factura Electrónica' o 'Boleta de Venta Electrónica'
	serie_correlativo: string; // Ej: 'F001-00000123'
	fecha_emision: string; // Ej: '2023-10-25 14:30:00'
	/** Tipo de cambio a soles, solo para comprobantes en moneda extranjera. */
	tipo_cambio?: number;

	// Entidades
	empresa: PrintCompanyData;
	cliente: PrintCustomerData;

	// Detalle
	items: PrintItemData[];
	totales: PrintTotalsData;

	// Pago
	/** Forma de pago legible, p. ej. 'Efectivo - Contado' */
	forma_pago?: string;
	/** Estado de pago: 'Pagado' | 'Pendiente' */
	estado_pago?: string;

	/** Metadatos adicionales para verticales/plugins (ej: MESA, MOZO, PLACA, etc.) */
	metadatos?: InvoiceMetadataItem[];

	/** Texto libre escrito por el usuario. Solo se imprime si tiene contenido. */
	info_adicional?: string;

	/** Documento relacionado para notas de crédito o débito. */
	documento_relacionado?: RelatedDocumentData;

	// Extra SUNAT
	/** Hash de la firma digital (DigestValue); el QR usa sus primeros 28 caracteres. */
	hash_cpe?: string;
	/**
	 * Cadena ya armada para el QR. Si se omite, `InvoiceTemplate` la construye
	 * desde los datos del comprobante con `buildInvoiceQrString`.
	 */
	qr_code_data?: string;
	resolucion_sunat?: string; // Texto legal requerido
}
