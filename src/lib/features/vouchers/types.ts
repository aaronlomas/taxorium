export interface Voucher {
	id: number;
	fecha_de_emision: string;
	cliente: string;
	numero_comprobante: string;
	/** Estado de validez tributaria; una observación de SUNAT conserva 'aceptado'. */
	estado_validez: 'registrado' | 'rechazado' | 'aceptado' | 'anulado';
	estado_pago: 'pendiente' | 'parcial' | 'pagado';
	moneda: string;
	/** Tipo de cambio a soles; `null` para comprobantes emitidos en soles. */
	tipo_cambio: number | null;
	gravado: number;
	igv: number;
	total: number;
	/** Saldo pendiente de cobro; `null` en comprobantes antiguos sin el dato. */
	monto_neto_pendiente: number | null;
	estado: boolean;
	hash_cpe: string | null;
	/** 0=Pendiente, 1=En proceso, 2=Aceptado, 3=Rechazado, 4=Anulado, 5=Observado */
	estado_sunat: number;
	codigo_cdr: string | null;
	descripcion_cdr: string | null;
	forma_pago?: string;
	fecha_vencimiento?: string | null;
}

export interface VoucherItem {
	unidad: string;
	cantidad: number;
	/** Precio unitario final, con IGV incluido. */
	precio_unitario: number;
	/** Importe total de la línea con IGV incluido. */
	total: number;
	/** Código de afectación del catálogo 07 de SUNAT. */
	afectacion: string;
	/** El ítem es una bolsa plástica sujeta al ICBPER (impuesto fijo por unidad). */
	tiene_icbper?: boolean;
	descripcion: string;
}

/** Línea de detalle de un comprobante ya registrado. */
export interface VoucherDetalle {
	descripcion: string;
	cantidad: number;
	precio_unitario: number;
	total: number;
	unidad: string;
	/** Código de afectación del catálogo 07 de SUNAT. */
	afectacion: string;
}

export interface CreateVoucherPayload {
	fecha_de_emision: string;
	cliente: string;
	numero_comprobante: string;
	serie: string;
	correlativo: number;
	/** Código de local anexo del emisor (catálogo 22 de SUNAT, ej. "0000"). */
	establecimiento?: string;
	tipo_comprobante: string;
	moneda: string;
	/** Tipo de cambio a soles (obligatorio cuando la moneda no es PEN). */
	tipo_cambio?: number;
	estado_pago?: 'pendiente' | 'parcial' | 'pagado';
	/** Importe que el cliente deja como pago inicial al emitir (0 si no hay). */
	pago_inicial?: number;
	/** Medio del pago inicial (Efectivo, Yape, Transferencia...). */
	metodo_pago?: string;
	/** Forma de pago SUNAT: 'Contado' o 'Credito'. */
	forma_pago?: string;
	/** Fecha de vencimiento si la venta es al crédito. */
	fecha_vencimiento?: string;
	emisor_ruc: string;
	emisor_razon_social: string;
	emisor_ubigeo: string;
	emisor_direccion: string;
	receptor_tipo_doc: string;
	receptor_num_doc: string;
	tipo_operacion: string;
	/** Tarifa ICBPER por bolsa vigente (S/ 0.50 por defecto). */
	tasa_icbper: number;
	/** Caja física que origina la venta (la asigna el backend en cajas HTTP). */
	caja_id?: number | null;
	items: VoucherItem[];
	/** Cronograma de cuotas cuando la venta es al crédito */
	cuotas?: Array<{
		numero: number;
		monto: number;
		fecha_vencimiento: string;
	}>;
}

/** Cuota del cronograma de cobranza de un comprobante al crédito. */
export interface Cuota {
	id: number;
	comprobante_id: number;
	numero: number;
	monto: number;
	fecha_vencimiento: string;
	estado: 'pendiente' | 'pagado';
	/** Suma de los abonos imputados a esta cuota. */
	monto_pagado: number;
}

/** Abono o recibo de caja imputado a un comprobante. */
export interface Pago {
	id: number;
	comprobante_id: number;
	/** Cuota a la que se imputó el abono; `null` si fue directo al saldo. */
	cuota_id: number | null;
	monto: number;
	fecha_pago: string;
	metodo_pago: string;
	referencia: string | null;
	nota: string | null;
}

/** Estado completo de la cobranza de un comprobante. */
export interface CobranzaResumen {
	comprobante_id: number;
	numero_comprobante: string;
	total: number;
	pagado: number;
	saldo: number;
	estado_pago: 'pendiente' | 'parcial' | 'pagado';
	cuotas: Cuota[];
	pagos: Pago[];
}

export interface CreateCuotaPayload {
	/** Orden de la cuota; si se omite se usa el siguiente número libre. */
	numero?: number;
	monto: number;
	fecha_vencimiento: string;
}

export interface CreatePagoPayload {
	cuota_id?: number | null;
	monto: number;
	/** Fecha del abono (YYYY-MM-DD o DD/MM/YYYY); por defecto, ahora. */
	fecha_pago?: string;
	metodo_pago: string;
	referencia?: string;
	nota?: string;
	/** Caja física que registra el cobro (la asigna el backend en cajas HTTP). */
	caja_id?: number | null;
}
